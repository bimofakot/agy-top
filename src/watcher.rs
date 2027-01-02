use crate::app::LogEvent;
use crate::config::{agy_cli_log_dir, desktop_log_path};
use chrono::{NaiveTime, TimeZone, Utc};
use chrono_tz::America::Los_Angeles;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use regex::Regex;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct LogUpdate {
    pub file_name: String,
    pub events: Vec<LogEvent>,
}

/// Menghitung batas waktu reset kuota harian terakhir (00:00 PT -> SystemTime).
fn last_quota_reset_time() -> SystemTime {
    let now_pt = Utc::now().with_timezone(&Los_Angeles);
    let midnight = NaiveTime::from_hms_opt(0, 0, 0).unwrap();
    let reset_pt = Los_Angeles
        .from_local_datetime(&now_pt.date_naive().and_time(midnight))
        .earliest()
        .unwrap_or(now_pt);
    let secs = reset_pt.timestamp().max(0) as u64;
    UNIX_EPOCH + Duration::from_secs(secs)
}

/// Mengambil semua `cli-*.log` sejak reset terakhir, urut dari terlama ke terbaru.
fn cli_logs_since(dir: &Path, since: SystemTime) -> Vec<(SystemTime, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if !(name.starts_with("cli-") && name.ends_with(".log")) {
                return None;
            }
            let mtime = entry.metadata().ok()?.modified().ok()?;
            if mtime >= since {
                Some((mtime, path))
            } else {
                None
            }
        })
        .collect();

    files.sort_by_key(|(mtime, _)| *mtime);
    files
}

pub fn parse_glog_line(
    line: &str,
    model_re: &Regex,
    retry_re: &Regex,
    quota_re: &Regex,
) -> Option<LogEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(cap) = model_re.captures(trimmed) {
        return Some(LogEvent::ModelChanged(cap[1].to_string()));
    }

    let lower = trimmed.to_lowercase();
    if lower.contains("error 429")
        || lower.contains("resource_exhausted")
        || lower.contains("exceeded your current quota")
    {
        let model = extract_model_hint(&lower);
        let retry_secs = retry_re
            .captures(trimmed)
            .and_then(|cap| cap.get(1))
            .and_then(|m| m.as_str().parse::<u64>().ok());
        let quota_limit = quota_re
            .captures(trimmed)
            .and_then(|cap| cap.get(1))
            .and_then(|m| m.as_str().parse::<u64>().ok());
        return Some(LogEvent::RateLimit429 {
            model,
            retry_secs,
            quota_limit,
            raw: strip_glog_prefix(trimmed),
        });
    }

    let is_503 = lower.contains("error 503")
        || lower.contains("http 503")
        || lower.contains("http/1.1 503")
        || lower.contains("503 service unavailable")
        || (lower.contains("unavailable") && lower.contains("demand"));
    if is_503 {
        let model = extract_model_hint(&lower);
        return Some(LogEvent::Unavailable503 {
            model,
            raw: strip_glog_prefix(trimmed),
        });
    }

    if lower.contains("cli program exited") {
        return Some(LogEvent::SessionExit(strip_glog_prefix(trimmed)));
    }

    let is_http_call = lower.contains("http_helpers.go")
        && lower.contains("/v1internal:")
        && !lower.contains("loadcodeassist")
        && !lower.contains("fetchavailablemodels");

    let is_request = is_http_call
        || lower.contains("sending user message")
        || lower.contains("user_message")
        || lower.contains("generate_content")
        || lower.contains("generatecontent")
        || lower.contains("streamgeneratecontent")
        || lower.contains("calling api");
    if is_request {
        return Some(LogEvent::Info(strip_glog_prefix(trimmed)));
    }

    None
}

fn extract_model_hint(lower: &str) -> String {
    if lower.contains("hydrogen") {
        "4 Hydrogen".into()
    } else if lower.contains("3.8") {
        "3.8 Flash".into()
    } else if lower.contains("3.7") {
        "3.7 Flash".into()
    } else if lower.contains("3.6") {
        "3.6 Flash".into()
    } else {
        "Unknown".into()
    }
}

fn strip_glog_prefix(line: &str) -> String {
    line.split_once("] ")
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_else(|| line.to_string())
}

pub fn start_watcher() -> Receiver<LogUpdate> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let log_dir = agy_cli_log_dir();
        let desktop_log = desktop_log_path();
        let model_re = Regex::new(r#"label="([^"]+)""#).unwrap();
        // Mendukung format `retryDelay:45s` maupun JSON `"retryDelay": "45s"`
        let retry_re = Regex::new(r#"(?i)retryDelay"?\s*:\s*"?(\d+)\s*s"#).unwrap();
        let quota_re = Regex::new(r#"(?i)quotaValue"?\s*:\s*"?(\d+)"#).unwrap();

        let (fs_tx, fs_rx) = mpsc::channel::<notify::Result<Event>>();
        let mut _watcher: Option<RecommendedWatcher> = notify::recommended_watcher(fs_tx).ok();
        if let Some(w) = _watcher.as_mut() {
            let _ = w.watch(&log_dir, RecursiveMode::NonRecursive);
            if let Some(parent) = desktop_log.parent() {
                let _ = w.watch(parent, RecursiveMode::NonRecursive);
            }
        }

        let mut offsets: HashMap<PathBuf, u64> = HashMap::new();
        let mut last_label = String::new();

        loop {
            let since = last_quota_reset_time();
            let mut targets = cli_logs_since(&log_dir, since);

            // Fallback ke log Desktop hanya jika belum ada log CLI hari ini
            if targets.is_empty() && desktop_log.exists() {
                if let Ok(mtime) = fs::metadata(&desktop_log).and_then(|m| m.modified()) {
                    targets.push((mtime, desktop_log.clone()));
                }
            }

            // Buang offset file lama yang sudah melewati batas reset
            offsets.retain(|p, _| targets.iter().any(|(_, tp)| tp == p));

            let mut batch = Vec::new();
            let mut latest_name = "-".to_string();

            for (_, path) in &targets {
                latest_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("-")
                    .to_string();

                let offset = offsets.entry(path.clone()).or_insert(0);
                if let Ok(meta) = fs::metadata(path) {
                    if meta.len() < *offset {
                        *offset = 0; // Tangani file truncation / rotation
                    }
                    if meta.len() > *offset {
                        if let Ok(mut f) = File::open(path) {
                            if f.seek(SeekFrom::Start(*offset)).is_ok() {
                                let mut reader = BufReader::new(f);
                                let mut line = String::new();
                                while let Ok(n) = reader.read_line(&mut line) {
                                    if n == 0 {
                                        break;
                                    }
                                    *offset += n as u64;
                                    if let Some(ev) =
                                        parse_glog_line(&line, &model_re, &retry_re, &quota_re)
                                    {
                                        batch.push(ev);
                                    }
                                    line.clear();
                                }
                            }
                        }
                    }
                }
            }

            let label = if targets.len() > 1 {
                format!("{} ({} logs)", latest_name, targets.len())
            } else {
                latest_name
            };

            if !batch.is_empty() || (label != last_label && !targets.is_empty()) {
                last_label = label.clone();
                let _ = tx.send(LogUpdate {
                    file_name: label,
                    events: batch,
                });
            }

            let _ = fs_rx.recv_timeout(Duration::from_millis(500));
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regexes() -> (Regex, Regex, Regex) {
        (
            Regex::new(r#"label="([^"]+)""#).unwrap(),
            Regex::new(r#"(?i)retryDelay"?\s*:\s*"?(\d+)\s*s"#).unwrap(),
            Regex::new(r#"(?i)quotaValue"?\s*:\s*"?(\d+)"#).unwrap(),
        )
    }

    #[test]
    fn parses_429_with_retry_delay_and_quota_value() {
        let (model_re, retry_re, quota_re) = regexes();
        let line = r#"E0101 02:54:00.000000 123] Error 429: RESOURCE_EXHAUSTED model:gemini-3.8-flash quotaValue:20 retryDelay:47645s"#;
        match parse_glog_line(line, &model_re, &retry_re, &quota_re) {
            Some(LogEvent::RateLimit429 {
                model,
                retry_secs,
                quota_limit,
                ..
            }) => {
                assert_eq!(model, "3.8 Flash");
                assert_eq!(retry_secs, Some(47645));
                assert_eq!(quota_limit, Some(20));
            }
            other => panic!("expected RateLimit429, got {:?}", other),
        }
    }

    #[test]
    fn parses_429_json_style_retry_delay() {
        let (model_re, retry_re, quota_re) = regexes();
        let line = r#"E0101 02:54:00.000000 123] RESOURCE_EXHAUSTED model=gemini-4-hydrogen "quotaValue": "50" "retryDelay": "120s""#;
        match parse_glog_line(line, &model_re, &retry_re, &quota_re) {
            Some(LogEvent::RateLimit429 {
                model,
                retry_secs,
                quota_limit,
                ..
            }) => {
                assert_eq!(model, "4 Hydrogen");
                assert_eq!(retry_secs, Some(120));
                assert_eq!(quota_limit, Some(50));
            }
            other => panic!("expected RateLimit429, got {:?}", other),
        }
    }

    #[test]
    fn ignores_false_positive_503_in_log_id() {
        let (model_re, retry_re, quota_re) = regexes();
        let line = "I0101 02:50:00.000000 503] Tool confirmation for conversation abc";
        assert!(parse_glog_line(line, &model_re, &retry_re, &quota_re).is_none());
    }

    #[test]
    fn parses_real_503_error() {
        let (model_re, retry_re, quota_re) = regexes();
        let line = "E0101 02:51:00.000000 100] Error 503 Service Unavailable for gemini-3.6-flash";
        match parse_glog_line(line, &model_re, &retry_re, &quota_re) {
            Some(LogEvent::Unavailable503 { model, .. }) => assert_eq!(model, "3.6 Flash"),
            other => panic!("expected Unavailable503, got {:?}", other),
        }
    }

    #[test]
    fn parses_active_request_as_info() {
        let (model_re, retry_re, quota_re) = regexes();
        let line = "I0101 02:52:00.000000 503] Sending user message to conversation";
        assert!(matches!(
            parse_glog_line(line, &model_re, &retry_re, &quota_re),
            Some(LogEvent::Info(_))
        ));
    }

    #[test]
    fn ignores_startup_http_helpers_but_counts_generation_calls() {
        let (model_re, retry_re, quota_re) = regexes();
        let startup = "I0102 16:30:23.521425 276 http_helpers.go:974] URL: https://daily-cloudcode-pa.googleapis.com/v1internal:loadCodeAssist Trace: 0xabc";
        let gen_call = "I0102 16:31:00.000000 276 http_helpers.go:974] URL: https://daily-cloudcode-pa.googleapis.com/v1internal:streamGenerateContent Trace: 0xdef";
        assert!(parse_glog_line(startup, &model_re, &retry_re, &quota_re).is_none());
        assert!(matches!(
            parse_glog_line(gen_call, &model_re, &retry_re, &quota_re),
            Some(LogEvent::Info(_))
        ));
    }
}
