use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScreenConfig {
    pub wallpaper: String,
    pub fps: Option<u32>,
    pub silent: bool,
    pub volume: Option<u32>,
    pub scaling: Option<String>,
    pub clamping: Option<String>,
    pub no_mouse: bool,
    pub no_parallax: bool,
    pub no_fullscreen_pause: bool,
    pub no_audio_processing: bool,
    pub no_automute: bool,
}

pub type State = HashMap<String, ScreenConfig>;

fn state_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".local/share/wpe/state.json")
}

pub fn load() -> State {
    let path = state_path();
    let Ok(data) = fs::read(&path) else {
        return State::new();
    };
    serde_json::from_slice(&data).unwrap_or_default()
}

pub fn save(state: &State) -> Result<()> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(state)?;
    fs::write(path, json)?;
    Ok(())
}
