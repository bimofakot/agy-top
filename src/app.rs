use crate::config::{agy_cli_dir, load_active_session, load_slots, ActiveSession, KeySlot};
use chrono::{DateTime, Duration as ChronoDuration, NaiveTime, TimeZone, Utc};
use chrono_tz::America::Los_Angeles;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::time::{Duration, Instant};

pub const FREE_MODELS: [&str; 4] = ["3.8 Flash", "3.7 Flash", "3.6 Flash", "4 Hydrogen"];

pub const THEMES: [&str; 8] = [
    "Midnight (Dark)",
    "Daylight (Light)",
    "Nord",
    "Dracula",
    "Gruvbox",
    "Tokyo Night",
    "Classic",
    "Auto (Transparent)",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Prefs {
    #[serde(default)]
    theme_index: usize,
}

fn prefs_path() -> std::path::PathBuf {
    agy_cli_dir().join("agy-top-prefs.json")
}

fn load_prefs() -> Prefs {
    fs::read_to_string(prefs_path())
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_prefs(theme_index: usize) {
    let dir = agy_cli_dir();
    let _ = fs::create_dir_all(&dir);
    let prefs = Prefs { theme_index };
    if let Ok(json) = serde_json::to_string_pretty(&prefs) {
        let _ = fs::write(prefs_path(), format!("{json}\n"));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedFilter {
    All,
    Errors,
    Models,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelHealth {
    Idle,
    Ok,
    HighDemand,
    Exhausted,
}

#[derive(Debug, Clone)]
pub struct ModelState {
    pub name: &'static str,
    pub health: ModelHealth,
    pub requests: u64,
    pub quota_limit: Option<u64>,
    pub blocked_until: Option<Instant>,
}

impl ModelState {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            health: ModelHealth::Idle,
            requests: 0,
            quota_limit: None,
            blocked_until: None,
        }
    }

    pub fn remaining_block_secs(&self) -> Option<u64> {
        self.blocked_until.and_then(|until| {
            let now = Instant::now();
            if until > now {
                Some((until - now).as_secs())
            } else {
                None
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct EventEntry {
    pub tag: &'static str,
    pub text: String,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub enum LogEvent {
    ModelChanged(String),
    RateLimit429 {
        model: String,
        retry_secs: Option<u64>,
        quota_limit: Option<u64>,
        raw: String,
    },
    Unavailable503 {
        model: String,
        raw: String,
    },
    SessionExit(String),
    Info(String),
}

pub struct App {
    pub slots: BTreeMap<usize, KeySlot>,
    pub active_session: Option<ActiveSession>,
    pub inspected_slot: Option<usize>,
    pub current_model: String,
    pub active_log_name: String,
    pub models: Vec<ModelState>,
    pub events: VecDeque<EventEntry>,
    pub feed_scroll: usize,
    pub rpm_history: VecDeque<u64>,
    pub current_minute_hits: u64,
    pub last_minute_tick: Instant,
    pub started_at: Instant,
    pub last_event_at: Option<Instant>,
    pub count_429: u64,
    pub count_503: u64,
    pub count_mdl: u64,
    pub theme_index: usize,
    pub theme_prev_index: usize,
    pub theme_cursor: usize,
    pub show_theme_picker: bool,
    pub slot_cursor: usize,
    pub slot_query: String,
    pub show_slot_picker: bool,
    pub feed_filter: FeedFilter,
    pub feed_paused: bool,
    pub show_help: bool,
    pub no_color: bool,
    pub spinner_tick: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let prefs = load_prefs();
        let theme_index = prefs.theme_index % THEMES.len();
        let no_color = std::env::var_os("NO_COLOR").is_some();
        let models = FREE_MODELS.iter().map(|m| ModelState::new(m)).collect();
        let mut rpm_history = VecDeque::with_capacity(40);
        for _ in 0..40 {
            rpm_history.push_back(0);
        }
        Self {
            slots: load_slots(),
            active_session: load_active_session(),
            inspected_slot: None,
            current_model: "-".to_string(),
            active_log_name: "-".to_string(),
            models,
            events: VecDeque::with_capacity(200),
            feed_scroll: 0,
            rpm_history,
            current_minute_hits: 0,
            last_minute_tick: Instant::now(),
            started_at: Instant::now(),
            last_event_at: None,
            count_429: 0,
            count_503: 0,
            count_mdl: 0,
            theme_index,
            theme_prev_index: theme_index,
            theme_cursor: theme_index,
            show_theme_picker: false,
            slot_cursor: 0,
            slot_query: String::new(),
            show_slot_picker: false,
            feed_filter: FeedFilter::All,
            feed_paused: false,
            show_help: false,
            no_color,
            spinner_tick: 0,
            should_quit: false,
        }
    }

    pub fn reload_config(&mut self) {
        self.slots = load_slots();
        self.active_session = load_active_session();
    }

    pub fn total_requests(&self) -> u64 {
        self.models.iter().map(|m| m.requests).sum()
    }

    pub fn uptime_label(&self) -> String {
        let secs = self.started_at.elapsed().as_secs();
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if h > 0 {
            format!("{h}j {m:02}m {s:02}d")
        } else if m > 0 {
            format!("{m}m {s:02}d")
        } else {
            format!("{s}d")
        }
    }

    pub fn is_recently_active(&self) -> bool {
        self.last_event_at
            .map(|t| t.elapsed() < Duration::from_secs(3))
            .unwrap_or(false)
    }

    pub fn reset_local_counts(&mut self) {
        for m in &mut self.models {
            m.requests = 0;
            m.quota_limit = None;
            m.health = ModelHealth::Idle;
            m.blocked_until = None;
        }
        self.current_minute_hits = 0;
        self.count_429 = 0;
        self.count_503 = 0;
        self.count_mdl = 0;
        self.feed_scroll = 0;
        for v in &mut self.rpm_history {
            *v = 0;
        }
        self.push_event("[SYS]", "Hitungan lokal direset");
    }

    pub fn cycle_filter(&mut self) {
        self.feed_filter = match self.feed_filter {
            FeedFilter::All => FeedFilter::Errors,
            FeedFilter::Errors => FeedFilter::Models,
            FeedFilter::Models => FeedFilter::All,
        };
        self.feed_scroll = 0;
    }

    pub fn filtered_events(&self) -> Vec<&EventEntry> {
        self.events
            .iter()
            .rev()
            .filter(|e| match self.feed_filter {
                FeedFilter::All => true,
                FeedFilter::Errors => e.tag == "[429]" || e.tag == "[503]",
                FeedFilter::Models => e.tag == "[MDL]",
            })
            .collect()
    }

    /// Scroll ke atas = kembali ke event terbaru (offset -> 0).
    pub fn scroll_feed_up(&mut self, amount: usize) {
        self.feed_scroll = self.feed_scroll.saturating_sub(amount);
    }

    /// Scroll ke bawah = melihat event yang lebih lama (offset naik).
    pub fn scroll_feed_down(&mut self, amount: usize) {
        let max_scroll = self.filtered_events().len().saturating_sub(1);
        self.feed_scroll = (self.feed_scroll + amount).min(max_scroll);
    }

    /// Home / g = lompat ke event terbaru (paling atas).
    pub fn scroll_feed_top(&mut self) {
        self.feed_scroll = 0;
    }

    /// End / G = lompat ke event terlama (paling bawah).
    pub fn scroll_feed_bottom(&mut self) {
        self.feed_scroll = self.filtered_events().len().saturating_sub(1);
    }

    // --- Theme Picker Popup (live preview + simpan preferensi) ---
    pub fn open_theme_picker(&mut self) {
        self.show_help = false;
        self.show_slot_picker = false;
        self.theme_prev_index = self.theme_index;
        self.theme_cursor = self.theme_index;
        self.show_theme_picker = true;
    }

    pub fn cancel_theme_picker(&mut self) {
        self.theme_index = self.theme_prev_index;
        self.show_theme_picker = false;
    }

    pub fn confirm_theme_picker(&mut self) {
        self.theme_index = self.theme_cursor % THEMES.len();
        save_prefs(self.theme_index);
        self.show_theme_picker = false;
    }

    pub fn theme_cursor_next(&mut self) {
        self.theme_cursor = (self.theme_cursor + 1) % THEMES.len();
        self.theme_index = self.theme_cursor;
    }

    pub fn theme_cursor_prev(&mut self) {
        self.theme_cursor = if self.theme_cursor == 0 {
            THEMES.len() - 1
        } else {
            self.theme_cursor - 1
        };
        self.theme_index = self.theme_cursor;
    }

    // --- Slot Picker Popup (20+ akun + kotak pencarian langsung) ---
    pub fn filtered_slot_rows(&self) -> Vec<(String, Option<usize>)> {
        let q = self.slot_query.trim().to_lowercase();
        let mut rows = Vec::new();
        if q.is_empty() || "live aktif 0".contains(&q) {
            rows.push(("0 / Live (ikuti sesi aktif)".to_string(), None));
        }
        for (&k, s) in &self.slots {
            let label = format!("agy{:<2} | {} ({})", k, s.project, s.akun);
            if q.is_empty() || label.to_lowercase().contains(&q) {
                rows.push((label, Some(k)));
            }
        }
        rows
    }

    pub fn open_slot_picker(&mut self) {
        self.show_help = false;
        self.show_theme_picker = false;
        self.slot_query.clear();
        let rows = self.filtered_slot_rows();
        self.slot_cursor = rows
            .iter()
            .position(|(_, opt)| *opt == self.inspected_slot)
            .unwrap_or(0);
        self.show_slot_picker = true;
    }

    pub fn slot_query_push(&mut self, c: char) {
        self.slot_query.push(c);
        self.slot_cursor = 0;
    }

    pub fn slot_query_pop(&mut self) {
        self.slot_query.pop();
        self.slot_cursor = 0;
    }

    pub fn slot_cursor_next(&mut self) {
        let total = self.filtered_slot_rows().len();
        if total > 0 {
            self.slot_cursor = (self.slot_cursor + 1) % total;
        }
    }

    pub fn slot_cursor_prev(&mut self) {
        let total = self.filtered_slot_rows().len();
        if total > 0 {
            self.slot_cursor = if self.slot_cursor == 0 {
                total - 1
            } else {
                self.slot_cursor - 1
            };
        }
    }

    pub fn confirm_slot_picker(&mut self) {
        let rows = self.filtered_slot_rows();
        if let Some((_, opt)) = rows.get(self.slot_cursor) {
            self.inspected_slot = *opt;
        }
        self.show_slot_picker = false;
        self.slot_query.clear();
    }

    pub fn push_event(&mut self, tag: &'static str, text: impl Into<String>) {
        let text = text.into();
        self.last_event_at = Some(Instant::now());
        if let Some(last) = self.events.back_mut() {
            if last.tag == tag && last.text == text {
                last.count += 1;
                return;
            }
        }
        if self.events.len() >= 200 {
            self.events.pop_front();
        }
        self.events.push_back(EventEntry {
            tag,
            text,
            count: 1,
        });
    }

    pub fn handle_log_event(&mut self, event: LogEvent) {
        match event {
            LogEvent::ModelChanged(label) => {
                if self.current_model != label {
                    self.current_model = label.clone();
                    self.count_mdl += 1;
                    self.push_event("[MDL]", label);
                }
            }
            LogEvent::RateLimit429 {
                model,
                retry_secs,
                quota_limit,
                raw,
            } => {
                self.count_429 += 1;
                let wait = retry_secs.unwrap_or(60 * 60);
                if let Some(m) = self.find_model_mut(&model) {
                    m.health = ModelHealth::Exhausted;
                    m.blocked_until = Some(Instant::now() + Duration::from_secs(wait));
                    if quota_limit.is_some() {
                        m.quota_limit = quota_limit;
                    }
                }
                let limit_tag = quota_limit.map(|l| format!("/{}", l)).unwrap_or_default();
                self.push_event(
                    "[429]",
                    format!(
                        "{} ({}s{}) | {}",
                        model,
                        wait,
                        limit_tag,
                        truncate(&raw, 28)
                    ),
                );
            }
            LogEvent::Unavailable503 { model, raw } => {
                self.count_503 += 1;
                if let Some(m) = self.find_model_mut(&model) {
                    m.health = ModelHealth::HighDemand;
                    m.blocked_until = Some(Instant::now() + Duration::from_secs(60));
                }
                self.push_event("[503]", format!("{} | {}", model, truncate(&raw, 36)));
            }
            LogEvent::SessionExit(raw) => {
                self.push_event("[END]", truncate(&raw, 44));
            }
            LogEvent::Info(raw) => {
                self.current_minute_hits += 1;
                let active = self.current_model.clone();
                if let Some(m) = self.find_model_mut(&active) {
                    m.requests += 1;
                    if m.health == ModelHealth::Idle {
                        m.health = ModelHealth::Ok;
                    }
                }
                self.push_event("[INF]", truncate(&raw, 44));
            }
        }
    }

    fn find_model_mut(&mut self, hint: &str) -> Option<&mut ModelState> {
        let lower = hint.to_lowercase();
        self.models.iter_mut().find(|m| {
            let key = m.name.to_lowercase();
            lower.contains(&key)
                || (key.contains("hydrogen") && lower.contains("hydrogen"))
                || (key.contains("3.8") && lower.contains("3.8"))
                || (key.contains("3.7") && lower.contains("3.7"))
                || (key.contains("3.6") && lower.contains("3.6"))
        })
    }

    pub fn tick(&mut self) {
        if !self.feed_paused {
            self.spinner_tick = self.spinner_tick.wrapping_add(1);
        }
        if self.last_minute_tick.elapsed() >= Duration::from_secs(60) {
            if self.rpm_history.len() >= 40 {
                self.rpm_history.pop_front();
            }
            self.rpm_history.push_back(self.current_minute_hits);
            self.current_minute_hits = 0;
            self.last_minute_tick = Instant::now();
        }
        for m in &mut self.models {
            if let Some(until) = m.blocked_until {
                if Instant::now() >= until {
                    m.blocked_until = None;
                    m.health = ModelHealth::Idle;
                }
            }
        }
    }

    fn next_reset_pt(&self) -> (DateTime<chrono_tz::Tz>, DateTime<chrono_tz::Tz>) {
        let now_utc: DateTime<Utc> = Utc::now();
        let now_pt = now_utc.with_timezone(&Los_Angeles);
        let tomorrow_date = now_pt
            .date_naive()
            .succ_opt()
            .unwrap_or(now_pt.date_naive());
        let midnight = NaiveTime::from_hms_opt(0, 0, 0).unwrap();
        let next_pt = Los_Angeles
            .from_local_datetime(&tomorrow_date.and_time(midnight))
            .earliest()
            .unwrap_or(now_pt);
        (now_pt, next_pt)
    }

    pub fn countdown_to_reset(&self) -> String {
        let (now_pt, next_pt) = self.next_reset_pt();
        let diff = next_pt.signed_duration_since(now_pt);
        let secs = diff.num_seconds().max(0);
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{:02}:{:02}:{:02}", h, m, s)
    }

    /// Rasio progress hari berjalan menuju reset harian (0.0 -> 1.0).
    pub fn reset_progress(&self) -> f64 {
        let (now_pt, next_pt) = self.next_reset_pt();
        let remaining = next_pt.signed_duration_since(now_pt).num_seconds().max(0) as f64;
        let total = 86_400.0;
        ((total - remaining) / total).clamp(0.0, 1.0)
    }

    pub fn reset_wib_label(&self) -> String {
        let (_, next_pt) = self.next_reset_pt();
        let wib = next_pt.with_timezone(&Utc) + ChronoDuration::hours(7);
        format!("{} WIB", wib.format("%H:%M"))
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{}…", cut)
    }
}
