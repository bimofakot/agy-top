use crate::app::LogEvent;
use crate::config::{agy_cli_log_dir, desktop_log_path};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use regex::Regex;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, SystemTime};

pub struct LogUpdate {
    pub file_name: String,
    pub events: Vec<LogEvent>,
}

fn latest_cli_log(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with("cli-") && name.ends_with(".log") {
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                best = Some((mtime, path));
            }
        }
    }
    best.map(|(_, p)| p)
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
    if lower.contains("sending user message") || lower.contains("generate_content") {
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
        let retry_re = Regex::new(r"(?i)retryDelay\s*:\s*(\d+)\s*s").unwrap();
        let quota_re = Regex::new(r"(?i)quotaValue\s*:\s*(\d+)").unwrap();

        let (fs_tx, fs_rx) = mpsc::channel::<notify::Result<Event>>();
        let mut _watcher: Option<RecommendedWatcher> = notify::recommended_watcher(fs_tx).ok();
        if let Some(w) = _watcher.as_mut() {
            let _ = w.watch(&log_dir, RecursiveMode::NonRecursive);
            if let Some(parent) = desktop_log.parent() {
                let _ = w.watch(parent, RecursiveMode::NonRecursive);
            }
        }

        let mut active_path: Option<PathBuf> = None;
        let mut offset: u64 = 0;

        loop {
            let target = latest_cli_log(&log_dir).or_else(|| {
                if desktop_log.exists() {
                    Some(desktop_log.clone())
                } else {
                    None
                }
            });

            if let Some(path) = target {
                if active_path.as_ref() != Some(&path) {
                    active_path = Some(path.clone());
                    offset = 0;
                }
                if let Ok(meta) = fs::metadata(&path) {
                    if meta.len() < offset {
                        offset = 0; // Tangani file truncation / rotation
                    }
                    if meta.len() > offset {
                        if let Ok(mut f) = File::open(&path) {
                            if f.seek(SeekFrom::Start(offset)).is_ok() {
                                let mut reader = BufReader::new(f);
                                let mut line = String::new();
                                let mut batch = Vec::new();
                                while let Ok(n) = reader.read_line(&mut line) {
                                    if n == 0 {
                                        break;
                                    }
                                    offset += n as u64;
                                    if let Some(ev) =
                                        parse_glog_line(&line, &model_re, &retry_re, &quota_re)
                                    {
                                        batch.push(ev);
                                    }
                                    line.clear();
                                }
                                let file_name = path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("-")
                                    .to_string();
                                let _ = tx.send(LogUpdate {
                                    file_name,
                                    events: batch,
                                });
                            }
                        }
                    }
                }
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
            Regex::new(r"(?i)retryDelay\s*:\s*(\d+)\s*s").unwrap(),
            Regex::new(r"(?i)quotaValue\s*:\s*(\d+)").unwrap(),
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
}
