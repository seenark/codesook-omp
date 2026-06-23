mod config;
mod tui;

use crate::config::{default_config_path, load_shared_config};
use crate::tui::{AppExit, TuiApp};
use clap::Parser;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::{self, Stdout};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(name = "codesook-omp")]
struct Cli {
    #[arg(long)]
    config: Option<PathBuf>,
}

struct TerminalGuard {
    stdout: Stdout,
}

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        stdout.execute(EnterAlternateScreen)?;
        stdout.execute(EnableMouseCapture)?;
        Ok(Self { stdout })
    }

    fn terminal(&mut self) -> io::Result<Terminal<CrosstermBackend<&mut Stdout>>> {
        Terminal::new(CrosstermBackend::new(&mut self.stdout))
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = self.stdout.execute(DisableMouseCapture);
        let _ = self.stdout.execute(LeaveAlternateScreen);
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(AppExit::Success) => ExitCode::SUCCESS,
        Ok(AppExit::Failure) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::from(1)
        }
    }
}

fn run() -> anyhow::Result<AppExit> {
    let cli = Cli::parse();
    let config_path = match cli.config {
        Some(path) => path,
        None => default_config_path()?,
    };

    let mut app = match load_shared_config(&config_path) {
        Ok(config) => TuiApp::new(&config_path, config),
        Err(error) => TuiApp::invalid_config(&config_path, error.to_string()),
    };

    let mut guard = TerminalGuard::enter()?;
    let mut terminal = guard.terminal()?;
    app.run(&mut terminal)
}
