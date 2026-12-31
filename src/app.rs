use crate::config::{load_active_session, load_slots, ActiveSession, KeySlot};
use chrono::{DateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::America::Los_Angeles;
use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

pub const FREE_MODELS: [&str; 4] = ["3.8 Flash", "3.7 Flash", "3.6 Flash", "4 Hydrogen"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelHealth {
    Ready,
    HighDemand,
    Exhausted,
}

#[derive(Debug, Clone)]
pub struct ModelState {
    pub name: &'static str,
    pub health: ModelHealth,
    pub requests: u64,
    pub blocked_until: Option<Instant>,
}

impl ModelState {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            health: ModelHealth::Ready,
            requests: 0,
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
pub enum LogEvent {
    ModelChanged(String),
    RateLimit429 {
        model: String,
        raw: String,
    },
    Unavailable503 {
        model: String,
        raw: String,
    },
    SessionExit(String),
    #[allow(dead_code)]
    Info(String),
}

pub struct App {
    pub slots: BTreeMap<usize, KeySlot>,
    pub active_session: Option<ActiveSession>,
    pub inspected_slot: Option<usize>,
    pub current_model: String,
    pub active_log_name: String,
    pub models: Vec<ModelState>,
    pub events: VecDeque<String>,
    pub rpm_history: VecDeque<u64>,
    pub current_minute_hits: u64,
    pub last_minute_tick: Instant,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let models = FREE_MODELS.iter().map(|m| ModelState::new(m)).collect();
        let mut rpm_history = VecDeque::with_capacity(40);
        for _ in 0..40 {
            rpm_history.push_back(0);
        }
        Self {
            slots: load_slots(),
            active_session: load_active_session(),
            inspected_slot: None,
            current_model: "Gemini 3.8 Flash".to_string(),
            active_log_name: "-".to_string(),
            models,
            events: VecDeque::with_capacity(30),
            rpm_history,
            current_minute_hits: 0,
            last_minute_tick: Instant::now(),
            should_quit: false,
        }
    }

    pub fn reload_config(&mut self) {
        self.slots = load_slots();
        self.active_session = load_active_session();
    }

    pub fn reset_local_counts(&mut self) {
        for m in &mut self.models {
            m.requests = 0;
            m.health = ModelHealth::Ready;
            m.blocked_until = None;
        }
        self.current_minute_hits = 0;
        self.push_event("[SYS] Hitungan lokal direset");
    }

    pub fn push_event(&mut self, msg: impl Into<String>) {
        if self.events.len() >= 30 {
            self.events.pop_front();
        }
        self.events.push_back(msg.into());
    }

    pub fn handle_log_event(&mut self, event: LogEvent) {
        match event {
            LogEvent::ModelChanged(label) => {
                self.current_model = label.clone();
                self.push_event(format!("[MDL] {}", label));
            }
            LogEvent::RateLimit429 { model, raw } => {
                if let Some(m) = self.find_model_mut(&model) {
                    m.health = ModelHealth::Exhausted;
                    m.blocked_until = Some(Instant::now() + Duration::from_secs(60 * 60));
                }
                self.push_event(format!("[429] {} | {}", model, truncate(&raw, 36)));
            }
            LogEvent::Unavailable503 { model, raw } => {
                if let Some(m) = self.find_model_mut(&model) {
                    m.health = ModelHealth::HighDemand;
                    m.blocked_until = Some(Instant::now() + Duration::from_secs(60));
                }
                self.push_event(format!("[503] {} | {}", model, truncate(&raw, 36)));
            }
            LogEvent::SessionExit(raw) => {
                self.push_event(format!("[END] {}", truncate(&raw, 40)));
            }
            LogEvent::Info(raw) => {
                self.current_minute_hits += 1;
                let active = self.current_model.clone();
                if let Some(m) = self.find_model_mut(&active) {
                    m.requests += 1;
                }
                self.push_event(format!("[INF] {}", truncate(&raw, 40)));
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
                    m.health = ModelHealth::Ready;
                }
            }
        }
    }

    pub fn countdown_to_reset(&self) -> String {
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
        let diff = next_pt.signed_duration_since(now_pt);
        let secs = diff.num_seconds().max(0);
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{:02}:{:02}:{:02}", h, m, s)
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
