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

//! Runs every declared plugin that is not turned off as a child process: starts, restarts and stops them.
//!
//! A plugin gets `PYBALL_API_URL`, `PYBALL_API_TOKEN` and `PYBALL_PLUGIN_NAME` in its
//! environment and runs in its own process group from the workspace. Its output, stdout and
//! stderr together, goes to the log one record per line. A crash is logged and restarted,
//! never fatal to the core: each restart is a warning that says how the plugin ended and,
//! when it failed, its last lines of output. Restarts wait 1 s, doubling up to 60 s; a run
//! that lasted 60 s resets the wait.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::process::{Child, Command};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::api::Credentials;
use crate::config::Plugin;

/// Lines of a plugin's output its crash alert repeats.
pub const LAST_LINES: usize = 10;

/// The most characters of output a crash alert repeats, so it fits one Telegram message.
pub const LAST_OUTPUT_CHARS: usize = 2000;

/// The first wait before restarting a plugin that ended.
const MIN_BACKOFF: Duration = Duration::from_secs(1);
/// The longest wait before restarting a plugin: the wait doubles at each restart.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// How long a plugin must run for its next restart to wait [`MIN_BACKOFF`] again.
const STABLE_AFTER: Duration = Duration::from_secs(60);
/// How long a plugin has to exit after SIGTERM before it is killed.
#[cfg(unix)]
const STOP_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the output of a plugin that ended is still read: a process it left behind may
/// hold the pipe open.
const DRAIN_TIMEOUT: Duration = Duration::from_secs(1);

/// The running plugins, kept running until [`Supervisor::stop`].
pub struct Supervisor {
    /// The declared plugins.
    plugins: Vec<Plugin>,
    /// The tokens the plugins run with.
    credentials: Arc<Credentials>,
    /// The plugin API's URL.
    api_url: String,
    /// The workspace the plugins run in.
    cwd: PathBuf,
    /// Set to `true` to stop every plugin.
    stopping: watch::Sender<bool>,
    /// One task per plugin, keeping it running.
    tasks: Vec<JoinHandle<()>>,
}

impl Supervisor {
    /// Start each of `plugins` from `cwd`, with `api_url` and its token from `credentials`.
    pub fn start(
        plugins: &[Plugin],
        credentials: Arc<Credentials>,
        api_url: &str,
        cwd: PathBuf,
    ) -> Self {
        let (stopping, _) = watch::channel(false);
        let mut supervisor = Self {
            plugins: plugins.to_vec(),
            credentials,
            api_url: api_url.to_owned(),
            cwd,
            stopping,
            tasks: vec![],
        };
        supervisor.resume();
        supervisor
    }

    /// Stop restarting and stop every plugin: on Unix SIGTERM, then SIGKILL for what outlives
    /// the wait; on Windows a kill.
    pub async fn stop(&mut self) {
        self.stopping.send_replace(true);
        for task in std::mem::take(&mut self.tasks) {
            let _ = task.await;
        }
    }

    /// Start the plugins again once [`Supervisor::stop`] stopped them.
    pub fn resume(&mut self) {
        tracing::info!("{}", starting(&self.plugins));
        let (stopping, _) = watch::channel(false);
        self.tasks = self
            .plugins
            .iter()
            .filter(|plugin| plugin.enabled)
            .map(|plugin| {
                let run = Run {
                    plugin: plugin.clone(),
                    token: self
                        .credentials
                        .token_for(&plugin.name)
                        .unwrap_or_default()
                        .to_owned(),
                    api_url: self.api_url.clone(),
                    cwd: self.cwd.clone(),
                    stopping: stopping.subscribe(),
                };
                tokio::spawn(run.keep_running())
            })
            .collect();
        self.stopping = stopping;
    }
}

/// The line that says which of `plugins` start and which are turned off.
fn starting(plugins: &[Plugin]) -> String {
    let names = |on: bool| {
        let names: Vec<&str> = plugins
            .iter()
            .filter(|p| p.enabled == on)
            .map(|p| p.name.as_str())
            .collect();
        names.join(", ")
    };
    let (on, off) = (names(true), names(false));
    let mut line = if on.is_empty() {
        "No plugins to start".to_owned()
    } else {
        format!("Starting plugins: {on}")
    };
    if !off.is_empty() {
        line += &format!("; turned off: {off}");
    }
    line
}

/// How a run of a plugin ended, as its restart warning says it, and the output to repeat
/// after it: the last of `lines` after a failure, nothing after a clean exit.
pub fn ending(status: ExitStatus, lines: &VecDeque<String>) -> (String, String) {
    let ending = match (status.code(), signal_of(status)) {
        (_, Some(signal)) => format!("was killed by signal {signal}"),
        (Some(code), _) => format!("exited with code {code}"),
        (None, None) => "stopped".to_owned(),
    };
    if status.success() {
        return (ending, String::new());
    }
    let output = lines.iter().cloned().collect::<Vec<_>>().join("\n");
    let skip = output.chars().count().saturating_sub(LAST_OUTPUT_CHARS);
    (ending, output.chars().skip(skip).collect())
}

/// The signal that ended a plugin.
#[cfg(unix)]
fn signal_of(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

/// Windows ends processes with an exit code, never a signal.
#[cfg(windows)]
fn signal_of(_: ExitStatus) -> Option<i32> {
    None
}

/// One plugin, and what it is started with.
struct Run {
    /// The declared plugin.
    plugin: Plugin,
    /// Its API token.
    token: String,
    /// The plugin API's URL, given as `PYBALL_API_URL`.
    api_url: String,
    /// The workspace, which the plugin runs in.
    cwd: PathBuf,
    /// Becomes `true` when the plugin must stop.
    stopping: watch::Receiver<bool>,
}

impl Run {
    /// Run the plugin until it must stop, restarting it with a growing backoff when it ends.
    async fn keep_running(mut self) {
        let name = self.plugin.name.clone();
        let mut backoff = MIN_BACKOFF;
        while !*self.stopping.borrow() {
            let started = Instant::now();
            let Some((ending, output)) = self.run_once().await else {
                return;
            };
            if *self.stopping.borrow() {
                return;
            }
            if started.elapsed() >= STABLE_AFTER {
                backoff = MIN_BACKOFF;
            }
            let output = if output.is_empty() {
                output
            } else {
                format!("\nLast output:\n{output}")
            };
            tracing::warn!(
                plugin = %name,
                "Plugin {name} {ending}; restarting in {:.0}s{output}",
                backoff.as_secs_f64()
            );
            tokio::select! {
                _ = tokio::time::sleep(backoff) => {}
                _ = stopped(&mut self.stopping) => return,
            }
            backoff = (backoff * 2).min(MAX_BACKOFF);
        }
    }

    /// Run the plugin until it exits, and return how it ended and the output to repeat;
    /// `None` when the core is stopping and stopped it.
    async fn run_once(&mut self) -> Option<(String, String)> {
        let name = &self.plugin.name;
        let (mut child, mut output) = match self.spawn() {
            Ok(spawned) => spawned,
            Err(error) => return Some((format!("could not start: {error}"), String::new())),
        };
        let group = child.id().map_or(0, |pid| pid as i32);
        tracing::info!("Plugin {name} started (pid {group})");
        let mut last = VecDeque::with_capacity(LAST_LINES);
        loop {
            tokio::select! {
                line = output.recv() => {
                    let Some(line) = line else { break };
                    record(name, &line, &mut last);
                }
                _ = child.wait() => break,
                _ = stopped(&mut self.stopping) => {
                    terminate(&mut child, group).await;
                    return None;
                }
            }
        }
        kill(&mut child, group); // what it left running, or itself if it closed its output
        let status = child.wait().await.ok()?;
        let _ = tokio::time::timeout(DRAIN_TIMEOUT, async {
            while let Some(line) = output.recv().await {
                record(name, &line, &mut last);
            }
        })
        .await;
        Some(ending(status, &last))
    }

    /// Start the plugin, its stdout and stderr on one pipe, and return it with the lines a
    /// thread reads from that pipe.
    fn spawn(&self) -> std::io::Result<(Child, mpsc::Receiver<Vec<u8>>)> {
        let (reader, writer) = std::io::pipe()?;
        let mut command = Command::new(program(&self.plugin.command[0], &self.cwd));
        command
            .args(&self.plugin.command[1..])
            .current_dir(&self.cwd)
            .env("PYBALL_API_URL", &self.api_url)
            .env("PYBALL_API_TOKEN", &self.token)
            .env("PYBALL_PLUGIN_NAME", &self.plugin.name)
            .stdin(Stdio::null())
            .stdout(writer.try_clone()?)
            .stderr(writer)
            .kill_on_drop(true);
        #[cfg(unix)]
        command.process_group(0);
        // CREATE_NEW_PROCESS_GROUP: Ctrl+C reaches the core alone, which stops the plugin.
        // ponytail: no Job Object, so a hard kill of the core leaves plugins running and a
        // plugin's own children outlive it; add one when that bites.
        #[cfg(windows)]
        command.creation_flags(0x0000_0200);
        let child = command.spawn()?;
        drop(command); // closes our copies of the pipe's write end
        let (sender, output) = mpsc::channel(LAST_LINES);
        // A thread of its own: reading may outlive the plugin, and must not delay a stop.
        std::thread::spawn(move || {
            for line in BufReader::new(reader).split(b'\n') {
                let Ok(line) = line else { break };
                if sender.blocking_send(line).is_err() {
                    break;
                }
            }
        });
        Ok((child, output))
    }
}

/// What to spawn for `command`. Windows resolves a relative path from the core's folder, not
/// the plugin's, so one with a separator is joined to `cwd`; a bare name goes through `PATH`.
fn program(command: &str, cwd: &Path) -> PathBuf {
    if cfg!(windows) && Path::new(command).components().count() > 1 {
        cwd.join(command)
    } else {
        command.into()
    }
}

/// Log a line of a plugin's output, and keep it among the `last` ones.
fn record(name: &str, line: &[u8], last: &mut VecDeque<String>) {
    let text = String::from_utf8_lossy(line).trim_end().to_owned();
    tracing::info!(plugin = %name, "{text}");
    if last.len() == LAST_LINES {
        last.pop_front();
    }
    last.push_back(text);
}

/// Wait until the core is stopping.
async fn stopped(stopping: &mut watch::Receiver<bool>) {
    let _ = stopping.wait_for(|stopping| *stopping).await;
}

/// SIGTERM the plugin's group, and SIGKILL it if it outlives the wait.
#[cfg(unix)]
async fn terminate(child: &mut Child, group: i32) {
    signal_group(group, libc::SIGTERM);
    if tokio::time::timeout(STOP_TIMEOUT, child.wait())
        .await
        .is_err()
    {
        signal_group(group, libc::SIGKILL);
        let _ = child.wait().await;
    }
}

/// Kill the plugin and wait until it is gone.
#[cfg(windows)]
async fn terminate(child: &mut Child, _group: i32) {
    let _ = child.kill().await;
}

/// SIGKILL the plugin's group.
#[cfg(unix)]
fn kill(_child: &mut Child, group: i32) {
    signal_group(group, libc::SIGKILL);
}

/// Kill the plugin, if it still runs.
#[cfg(windows)]
fn kill(child: &mut Child, _group: i32) {
    let _ = child.start_kill();
}

/// Signal the plugin's whole process group, so its own children stop with it.
#[cfg(unix)]
fn signal_group(group: i32, signal: i32) {
    if group > 0 {
        // SAFETY: killpg only sends a signal; a group already gone is ESRCH, ignored.
        unsafe {
            libc::killpg(group, signal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(count: usize) -> VecDeque<String> {
        (0..count).map(|i| format!("line {i}")).collect()
    }

    #[cfg(unix)]
    fn exited(code: i32) -> ExitStatus {
        std::os::unix::process::ExitStatusExt::from_raw(code << 8)
    }

    #[cfg(windows)]
    fn exited(code: u32) -> ExitStatus {
        std::os::windows::process::ExitStatusExt::from_raw(code)
    }

    #[test]
    fn a_failure_says_its_exit_code_and_repeats_the_output() {
        let (ending, output) = ending(exited(3), &lines(2));
        assert_eq!(ending, "exited with code 3");
        assert_eq!(output, "line 0\nline 1");
    }

    #[cfg(unix)]
    #[test]
    fn a_kill_says_its_signal() {
        let killed = std::os::unix::process::ExitStatusExt::from_raw(9);
        let (ending, output) = ending(killed, &VecDeque::new());
        assert_eq!(ending, "was killed by signal 9");
        assert_eq!(output, "");
    }

    #[test]
    fn a_clean_exit_repeats_no_output() {
        assert_eq!(
            ending(exited(0), &lines(3)),
            ("exited with code 0".to_owned(), String::new())
        );
    }

    /// A running executable cannot be deleted on Windows, which tells whether it runs.
    #[cfg(windows)]
    #[tokio::test]
    async fn a_relative_command_starts_from_the_workspace_and_stops() {
        for command in ["./plugins/probe", "./plugins/probe.exe"] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("plugins")).unwrap();
            let exe = dir.path().join("plugins/probe.exe");
            std::fs::copy(r"C:\Windows\System32\PING.EXE", &exe).unwrap();
            let plugins = [Plugin {
                name: "probe".to_owned(),
                command: [command, "-n", "600", "127.0.0.1"]
                    .map(String::from)
                    .to_vec(),
                scopes: Default::default(),
                enabled: true,
            }];
            let credentials = Arc::new(Credentials::new("secret", &plugins));
            let mut supervisor =
                Supervisor::start(&plugins, credentials, "", dir.path().to_owned());
            tokio::time::sleep(Duration::from_millis(500)).await;
            assert!(
                std::fs::remove_file(&exe).is_err(),
                "{command} did not start"
            );
            supervisor.stop().await;
            std::fs::remove_file(&exe).unwrap();
        }
    }

    #[test]
    fn the_start_names_the_plugins_that_run_and_those_turned_off() {
        let plugin = |name: &str, enabled| Plugin {
            name: name.to_owned(),
            command: vec![],
            scopes: Default::default(),
            enabled,
        };
        assert_eq!(starting(&[]), "No plugins to start");
        assert_eq!(
            starting(&[
                plugin("telegram", true),
                plugin("siesta", false),
                plugin("activity", true)
            ]),
            "Starting plugins: telegram, activity; turned off: siesta"
        );
        assert_eq!(
            starting(&[plugin("siesta", false)]),
            "No plugins to start; turned off: siesta"
        );
    }

    #[tokio::test]
    async fn a_plugin_turned_off_is_not_started() {
        let plugins = [Plugin {
            name: "off".to_owned(),
            command: vec!["./plugins/off".to_owned()],
            scopes: Default::default(),
            enabled: false,
        }];
        let credentials = Arc::new(Credentials::new("secret", &plugins));
        let mut supervisor = Supervisor::start(&plugins, credentials, "", PathBuf::new());
        assert!(supervisor.tasks.is_empty());
        supervisor.stop().await;
    }

    #[test]
    fn the_output_keeps_its_last_characters() {
        let long = VecDeque::from(["é".repeat(LAST_OUTPUT_CHARS), "tail".to_owned()]);
        let (_, output) = ending(exited(1), &long);
        assert_eq!(output.chars().count(), LAST_OUTPUT_CHARS);
        assert!(output.ends_with("é\ntail"));
    }
}
