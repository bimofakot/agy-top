use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct KeySlot {
    #[serde(rename = "Project", default)]
    pub project: String,
    #[serde(rename = "Akun", default)]
    pub akun: String,
    #[serde(rename = "Key", default)]
    #[allow(dead_code)]
    pub key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActiveSession {
    pub slot: usize,
    pub project: String,
    pub akun: String,
    #[allow(dead_code)]
    pub pid: Option<u32>,
    #[allow(dead_code)]
    pub started_at: Option<String>,
}

pub fn user_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn agy_cli_dir() -> PathBuf {
    user_home().join(".gemini").join("antigravity-cli")
}

pub fn agy_cli_log_dir() -> PathBuf {
    agy_cli_dir().join("log")
}

pub fn desktop_log_path() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| user_home().join("AppData").join("Roaming"))
        .join("Antigravity")
        .join("logs")
        .join("language_server.log")
}

pub fn load_slots() -> BTreeMap<usize, KeySlot> {
    let path = agy_cli_dir().join("aistudio-keys.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let Ok(str_map) = serde_json::from_str::<BTreeMap<String, KeySlot>>(&raw) else {
        return BTreeMap::new();
    };
    str_map
        .into_iter()
        .filter_map(|(k, v)| k.parse::<usize>().ok().map(|n| (n, v)))
        .collect()
}

pub fn load_active_session() -> Option<ActiveSession> {
    let path = agy_cli_dir().join("active-session.json");
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<ActiveSession>(&raw).ok()
}
