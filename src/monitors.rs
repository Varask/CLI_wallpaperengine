use anyhow::{Context, Result};
use serde::Deserialize;
use std::process::Command;

#[derive(Debug, Clone, Deserialize)]
pub struct Monitor {
    #[serde(rename = "id")]
    pub _id: u32,
    pub name: String,
    pub description: String,
    pub width: u32,
    pub height: u32,
    #[serde(rename = "refreshRate")]
    pub refresh_rate: f64,
    pub x: i32,
    pub y: i32,
    pub scale: f64,
    pub focused: bool,
}

pub fn get_monitors() -> Result<Vec<Monitor>> {
    let out = Command::new("hyprctl")
        .args(["monitors", "-j"])
        .output()
        .context("Failed to run `hyprctl monitors -j`. Is Hyprland running?")?;

    serde_json::from_slice(&out.stdout).context("Failed to parse hyprctl monitor JSON")
}
