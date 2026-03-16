mod apply;
mod monitors;
mod state;
mod ui;
mod wallpapers;

use anyhow::Result;
use clap::{Parser, Subcommand};

/// Control linux-wallpaperengine from the terminal
#[derive(Parser)]
#[command(name = "wpe", version)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Apply a wallpaper to a screen
    Apply(apply::ApplyArgs),
    /// Show monitor layout and wallpaper config (TUI)
    Ui,
    /// Re-apply all saved wallpapers (for autostart)
    Restore {
        /// Delay in seconds before restoring (useful for autostart)
        #[arg(short, long, default_value_t = 0)]
        delay: u64,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Cmd::Apply(args) => apply::run(&args),
        Cmd::Ui => {
            let monitors = monitors::get_monitors()?;
            let state = state::load();
            ui::run(&monitors, state)
        }
        Cmd::Restore { delay } => {
            if delay > 0 {
                std::thread::sleep(std::time::Duration::from_secs(delay));
            }
            let state = state::load();
            if state.is_empty() {
                eprintln!("wpe: no saved configuration found.");
                return Ok(());
            }
            for (screen, cfg) in &state {
                apply::spawn_for_screen(screen, cfg)?;
                println!("wpe: restored {} → {}", screen, cfg.wallpaper);
            }
            Ok(())
        }
    }
}
