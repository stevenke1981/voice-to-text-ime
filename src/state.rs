use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Mode {
    HoldToTalk,
    Toggle,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct UserConfig {
    pub mode: Mode,
    pub language: String,
    pub model_size: String,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_add_punctuation")]
    pub add_punctuation: bool,
    #[serde(default = "default_silence_timeout_ms")]
    pub silence_timeout_ms: u64,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            mode: Mode::HoldToTalk,
            language: "zh".to_string(),
            model_size: "tiny".to_string(),
            hotkey: default_hotkey(),
            add_punctuation: default_add_punctuation(),
            silence_timeout_ms: default_silence_timeout_ms(),
        }
    }
}

// Provide defaults for serde deserializing legacy config.json (new fields added in v0.3.0)
fn default_hotkey() -> String {
    "Alt".to_string()
}

fn default_add_punctuation() -> bool {
    false
}

fn default_silence_timeout_ms() -> u64 {
    3000
}

pub enum AppEvent {
    StartRecording,
    StopRecording,
    TranscriptionResult(String),
    StatusChanged(String),
    UpdateConfig(UserConfig),
    TrayQuit,
    TrayToggleSettings,
}

fn config_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("config.json")))
        .unwrap_or_else(|| std::path::PathBuf::from("config.json"))
}

pub fn load_config() -> UserConfig {
    if let Ok(data) = std::fs::read_to_string(config_path()) {
        if let Ok(config) = serde_json::from_str(&data) {
            return config;
        }
    }
    UserConfig::default()
}

pub fn save_config(config: &UserConfig) {
    if let Ok(data) = serde_json::to_string_pretty(config) {
        let _ = std::fs::write(config_path(), data);
    }
}
