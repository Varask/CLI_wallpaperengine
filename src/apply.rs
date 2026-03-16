use crate::state::{self, ScreenConfig};
use anyhow::{Context, Result, bail};
use clap::{Args, ValueEnum};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

const BINARY: &str = "linux-wallpaperengine";

#[derive(Debug, Clone, ValueEnum)]
pub enum Scaling {
    Stretch,
    Fit,
    Fill,
    Default,
}

impl Scaling {
    fn as_str(&self) -> &'static str {
        match self {
            Scaling::Stretch => "stretch",
            Scaling::Fit => "fit",
            Scaling::Fill => "fill",
            Scaling::Default => "default",
        }
    }
}

#[derive(Debug, Clone, ValueEnum)]
pub enum Clamping {
    Clamp,
    Border,
    Repeat,
}

impl Clamping {
    fn as_str(&self) -> &'static str {
        match self {
            Clamping::Clamp => "clamp",
            Clamping::Border => "border",
            Clamping::Repeat => "repeat",
        }
    }
}

/// Apply a wallpaper
#[derive(Debug, Args)]
pub struct ApplyArgs {
    /// Workshop ID or path to wallpaper folder
    pub wallpaper: String,

    // --- Display ---
    /// Target screen (e.g. DP-1, HDMI-1)
    #[arg(short, long)]
    pub screen: Option<String>,

    /// Windowed mode. Format: XxYxWxH (e.g. 0x0x1920x1080)
    #[arg(long)]
    pub window: Option<String>,

    /// Frame rate limit
    #[arg(long)]
    pub fps: Option<u32>,

    /// Scaling mode
    #[arg(long, value_enum)]
    pub scaling: Option<Scaling>,

    /// Texture clamping mode
    #[arg(long, value_enum)]
    pub clamping: Option<Clamping>,

    // --- Audio ---
    /// Mute wallpaper audio
    #[arg(long)]
    pub silent: bool,

    /// Volume level (0–128)
    #[arg(long)]
    pub volume: Option<u32>,

    /// Don't mute when other apps play audio
    #[arg(long)]
    pub no_automute: bool,

    /// Disable audio-reactive features
    #[arg(long)]
    pub no_audio_processing: bool,

    // --- Interaction ---
    /// Disable mouse interaction
    #[arg(long)]
    pub no_mouse: bool,

    /// Disable parallax effect
    #[arg(long)]
    pub no_parallax: bool,

    // --- Fullscreen pause ---
    /// Don't pause on fullscreen
    #[arg(long)]
    pub no_fullscreen_pause: bool,

    /// (Wayland) Pause only when fullscreen window is active
    #[arg(long)]
    pub fullscreen_pause_only_active: bool,

    /// (Wayland) Ignore fullscreen windows with this app_id
    #[arg(long)]
    pub fullscreen_pause_ignore_appid: Option<String>,

    // --- Properties ---
    /// List customizable properties, then exit
    #[arg(long)]
    pub list_props: bool,

    /// Override a property (repeatable). Format: name=value
    #[arg(long = "set-prop", value_name = "NAME=VALUE")]
    pub set_props: Vec<String>,

    // --- Misc ---
    /// Custom assets directory
    #[arg(long)]
    pub assets_dir: Option<String>,

    /// Save screenshot to file (PNG/JPEG/BMP)
    #[arg(long)]
    pub screenshot: Option<String>,
}

pub fn run(args: &ApplyArgs) -> Result<()> {
    for prop in &args.set_props {
        if !prop.contains('=') {
            bail!("--set-prop must be NAME=VALUE, got: {prop}");
        }
    }

    let mut cmd = Command::new(BINARY);

    if let Some(ref s) = args.screen {
        cmd.args(["--screen-root", s]);
    }
    if let Some(ref w) = args.window {
        cmd.args(["--window", w]);
    }
    if let Some(fps) = args.fps {
        cmd.args(["--fps", &fps.to_string()]);
    }
    if let Some(ref s) = args.scaling {
        cmd.args(["--scaling", s.as_str()]);
    }
    if let Some(ref c) = args.clamping {
        cmd.args(["--clamping", c.as_str()]);
    }
    if args.silent {
        cmd.arg("--silent");
    }
    if let Some(v) = args.volume {
        cmd.args(["--volume", &v.to_string()]);
    }
    if args.no_automute {
        cmd.arg("--noautomute");
    }
    if args.no_audio_processing {
        cmd.arg("--no-audio-processing");
    }
    if args.no_mouse {
        cmd.arg("--disable-mouse");
    }
    if args.no_parallax {
        cmd.arg("--disable-parallax");
    }
    if args.no_fullscreen_pause {
        cmd.arg("--no-fullscreen-pause");
    }
    if args.fullscreen_pause_only_active {
        cmd.arg("--fullscreen-pause-only-active");
    }
    if let Some(ref id) = args.fullscreen_pause_ignore_appid {
        cmd.args(["--fullscreen-pause-ignore-appid", id]);
    }
    if args.list_props {
        cmd.arg("--list-properties");
    }
    for prop in &args.set_props {
        cmd.args(["--set-property", prop]);
    }
    if let Some(ref dir) = args.assets_dir {
        cmd.args(["--assets-dir", dir]);
    }
    if let Some(ref file) = args.screenshot {
        cmd.args(["--screenshot", file]);
    }

    cmd.arg(&args.wallpaper);

    // Persist config before spawning
    if let Some(ref screen) = args.screen {
        let cfg = ScreenConfig {
            wallpaper: args.wallpaper.clone(),
            fps: args.fps,
            silent: args.silent,
            volume: args.volume,
            scaling: args.scaling.as_ref().map(|s| s.as_str().to_string()),
            clamping: args.clamping.as_ref().map(|c| c.as_str().to_string()),
            no_mouse: args.no_mouse,
            no_parallax: args.no_parallax,
            no_fullscreen_pause: args.no_fullscreen_pause,
            no_audio_processing: args.no_audio_processing,
            no_automute: args.no_automute,
        };
        let mut s = state::load();
        s.insert(screen.clone(), cfg);
        state::save(&s)?;
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .with_context(|| format!("Failed to launch `{BINARY}`. Is it installed and in PATH?"))?;

    Ok(())
}

/// Spawn linux-wallpaperengine in the background from a saved ScreenConfig.
/// Used by `wpe restore`.
pub fn spawn_for_screen(screen: &str, cfg: &ScreenConfig) -> Result<()> {
    let mut cmd = Command::new(BINARY);

    cmd.args(["--screen-root", screen]);

    if let Some(fps) = cfg.fps {
        cmd.args(["--fps", &fps.to_string()]);
    }
    if cfg.silent {
        cmd.arg("--silent");
    }
    if let Some(v) = cfg.volume {
        cmd.args(["--volume", &v.to_string()]);
    }
    if cfg.no_automute {
        cmd.arg("--noautomute");
    }
    if cfg.no_audio_processing {
        cmd.arg("--no-audio-processing");
    }
    if cfg.no_mouse {
        cmd.arg("--disable-mouse");
    }
    if cfg.no_parallax {
        cmd.arg("--disable-parallax");
    }
    if cfg.no_fullscreen_pause {
        cmd.arg("--no-fullscreen-pause");
    }
    if let Some(ref s) = cfg.scaling {
        cmd.args(["--scaling", s]);
    }
    if let Some(ref c) = cfg.clamping {
        cmd.args(["--clamping", c]);
    }

    cmd.arg(&cfg.wallpaper);

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .with_context(|| {
            format!("Failed to spawn `{BINARY}` for screen {screen}")
        })?;

    Ok(())
}
