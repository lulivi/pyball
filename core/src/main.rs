// Copyright (c) 2026 Luis Liñán
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! The `pyball` command: serve the workspace of `--config`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pyball::config::Config;
use pyball::{alerts, server};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The `--help` text.
const USAGE: &str = "usage: pyball [--config PATH]

PyBall server (manage, match)

  --config PATH  Path to config.toml (default: config.toml in the current folder,
                 else the one next to pyball)";

fn main() -> ExitCode {
    let mut config = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => match args.next() {
                Some(path) => config = Some(path.into()),
                None => return usage_error("--config needs a path"),
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => match other.strip_prefix("--config=") {
                Some(path) => config = Some(path.into()),
                None => return usage_error(&format!("unrecognized argument: {other}")),
            },
        }
    }
    let path: PathBuf = config.unwrap_or_else(|| {
        default_config(
            "config.toml".into(),
            std::env::current_exe().ok().as_deref(),
        )
    });
    let config = match Config::load(&path) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Configuration error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let (layer, sender) = config.alerts.clone().map(alerts::start).unzip();
    tracing_subscriber::registry()
        .with(LevelFilter::INFO)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_ansi(false)
                .with_writer(std::io::stderr),
        )
        .with(layer)
        .init();
    match sender {
        Some(_) => tracing::warn!("PyBall v{} started.", pyball::VERSION),
        None => {
            tracing::warn!("pyball.alerts.telegram is not configured: alerts will not be sent.")
        }
    }
    let (_reload, reloads) = server::reload_channel();
    let runtime = tokio::runtime::Runtime::new().expect("cannot start the async runtime");
    let code = match runtime.block_on(server::run(&path, config, reloads)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    };
    if let Some(sender) = sender {
        tracing::warn!("PyBall stopped.");
        sender.stop();
    }
    code
}

/// `here` or, when there is none, the `config.toml` next to `exe`: Finder starts a program
/// in `$HOME`.
fn default_config(here: PathBuf, exe: Option<&Path>) -> PathBuf {
    if here.exists() {
        return here;
    }
    exe.map(|exe| exe.with_file_name("config.toml"))
        .filter(|beside| beside.exists())
        .unwrap_or(here)
}

/// Print `message` after the usage, and exit with status 2.
fn usage_error(message: &str) -> ExitCode {
    eprintln!("{USAGE}\npyball: error: {message}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_config_here_wins_over_the_one_next_to_the_executable() {
        let dir = tempfile::tempdir().unwrap();
        let here = dir.path().join("here.toml");
        let exe = dir.path().join("pyball");
        let beside = dir.path().join("config.toml");
        assert_eq!(default_config(here.clone(), Some(&exe)), here);
        std::fs::write(&beside, "").unwrap();
        assert_eq!(default_config(here.clone(), Some(&exe)), beside);
        std::fs::write(&here, "").unwrap();
        assert_eq!(default_config(here.clone(), Some(&exe)), here);
    }
}
