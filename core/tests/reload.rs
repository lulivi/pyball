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

//! Reloading the configuration in-process: the new file is served, a bad one changes
//! nothing, and the plugins start again.

use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use pyball::config::Config;
use pyball::server::{self, Reload};

/// A plugin's command that logs its start to `starts` in the workspace, and stays up.
#[cfg(unix)]
const PROBE: &str = r#"["sh", "-c", "echo started >> starts; exec sleep 600"]"#;
/// A plugin's command that logs its start to `starts` in the workspace, and stays up. `ping`
/// outlives a kill of `cmd`, so it ends by itself.
#[cfg(windows)]
const PROBE: &str = r#"["cmd", "/c", "echo started>> starts & ping -n 30 127.0.0.1"]"#;

/// A config named `name` on `port`, running one plugin, [`PROBE`].
fn config_text(name: &str, port: u16) -> String {
    format!(
        r#"[pyball.core]
location = "Campo"
name = "{name}"
default_week_day = 3
default_hour = "20:00"
base_url = "http://localhost"
team_colors = ["white", "black", "red"]
locale = "C.UTF-8"
display_date_format = "%Y-%m-%d %H:%M"
data_dir = "data"
api_port = {port}
match_token = "scoreboard"
manage_token = "manage-0123456789-0123456789-012"

[pyball.plugins.probe]
command = {PROBE}
"#
    )
}

/// A free port, below the ephemeral range so that no other test or client is handed it.
fn free_port() -> u16 {
    static NEXT: AtomicU16 = AtomicU16::new(20_000);
    loop {
        let port = NEXT.fetch_add(1, Ordering::Relaxed);
        if TcpListener::bind(("0.0.0.0", port)).is_ok() {
            return port;
        }
    }
}

/// The name the manage manifest of the server on `port` carries, `None` while it is down.
async fn try_served_name(port: u16) -> Option<String> {
    tokio::task::spawn_blocking(move || {
        let url = format!("http://127.0.0.1:{port}/manifest-manage.json?token=secret");
        let text = ureq::get(&url)
            .call()
            .ok()?
            .body_mut()
            .read_to_string()
            .ok()?;
        let body: serde_json::Value = serde_json::from_str(&text).ok()?;
        Some(body["name"].as_str()?.to_owned())
    })
    .await
    .unwrap()
}

/// The name the manage manifest of the server on `port` carries.
async fn served_name(port: u16) -> String {
    try_served_name(port).await.unwrap()
}

/// The number of times the plugin started.
fn starts(file: &Path) -> usize {
    std::fs::read_to_string(file).map_or(0, |text| text.lines().count())
}

/// Wait up to 5 s for `expected` plugin starts, which the plugin logs on its own time, and
/// check that no other follows.
async fn assert_starts(file: &Path, expected: usize) {
    for _ in 0..100 {
        if starts(file) >= expected {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // Time for a start that should not happen to show up.
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(starts(file), expected);
}

/// Start the server on `file`'s config, and wait until it answers.
async fn start(file: &Path, port: u16) -> (Reload, tokio::task::JoinHandle<()>) {
    let (reload, reloads) = server::reload_channel();
    let (path, config) = (file.to_owned(), Config::load(file).unwrap());
    let task = tokio::spawn(async move {
        server::run(&path, config, reloads).await.unwrap();
    });
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    (reload, task)
}

#[tokio::test]
async fn a_reload_serves_the_new_value_and_restarts_the_plugins() {
    let dir = tempfile::tempdir().unwrap();
    let (file, log) = (dir.path().join("config.toml"), dir.path().join("starts"));
    let port = free_port();
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (reload, task) = start(&file, port).await;
    assert_eq!(served_name(port).await, "PyBall – Management Before");
    assert_starts(&log, 1).await;

    std::fs::write(&file, config_text("After", port)).unwrap();
    reload.trigger().await.unwrap();

    assert_eq!(served_name(port).await, "PyBall – Management After");
    assert_starts(&log, 2).await;
    task.abort();
}

#[tokio::test]
async fn an_invalid_file_keeps_the_previous_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let (file, log) = (dir.path().join("config.toml"), dir.path().join("starts"));
    let port = free_port();
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (reload, task) = start(&file, port).await;
    assert_starts(&log, 1).await;

    std::fs::write(&file, "not toml [").unwrap();
    assert!(reload.trigger().await.is_err());

    assert_eq!(served_name(port).await, "PyBall – Management Before");
    assert_starts(&log, 1).await;
    task.abort();
}

#[tokio::test]
async fn a_port_that_cannot_be_bound_keeps_the_previous_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let (port, taken) = (free_port(), TcpListener::bind("0.0.0.0:0").unwrap());
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (reload, task) = start(&file, port).await;

    let busy = taken.local_addr().unwrap().port();
    std::fs::write(&file, config_text("After", busy)).unwrap();
    assert!(reload.trigger().await.is_err());

    assert_eq!(served_name(port).await, "PyBall – Management Before");
    task.abort();
}

#[tokio::test]
async fn a_new_address_on_the_same_port_is_served_after_the_old_one_is_released() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let port = free_port();
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (reload, task) = start(&file, port).await;

    // 0.0.0.0 holds the port, so 127.0.0.1 binds only once the old socket is given up.
    let after = config_text("After", port)
        .replace("api_port =", "listen_address = \"127.0.0.1\"\napi_port =");
    std::fs::write(&file, after).unwrap();
    reload.trigger().await.unwrap();

    assert_eq!(served_name(port).await, "PyBall – Management After");
    task.abort();
}

#[tokio::test]
async fn an_address_that_cannot_be_bound_keeps_the_previous_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let port = free_port();
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (reload, task) = start(&file, port).await;

    // 192.0.2.1 (TEST-NET-1) is never an address of this machine.
    let after = config_text("After", port)
        .replace("api_port =", "listen_address = \"192.0.2.1\"\napi_port =");
    std::fs::write(&file, after).unwrap();
    assert!(reload.trigger().await.is_err());

    assert_eq!(served_name(port).await, "PyBall – Management Before");
    task.abort();
}

#[tokio::test]
async fn a_save_over_http_answers_then_the_new_configuration_serves() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let port = free_port();
    std::fs::write(&file, config_text("Before", port)).unwrap();
    let (_reload, task) = start(&file, port).await;

    let status = tokio::task::spawn_blocking(move || {
        let url = format!("http://127.0.0.1:{port}/api/config");
        let agent = ureq::Agent::new_with_config(
            ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(10)))
                .http_status_as_error(false)
                .build(),
        );
        let cookie = "pyball_manage_token=manage-0123456789-0123456789-012";
        let reply = agent
            .put(&url)
            .header("cookie", cookie)
            .header("content-type", "application/json")
            .send(r#"{ "core": { "name": "After" } }"#)
            .map(|r| r.status().as_u16());
        reply.map_err(|e| e.to_string())
    })
    .await
    .unwrap();

    assert_eq!(status, Ok(200));
    for _ in 0..50 {
        if try_served_name(port)
            .await
            .is_some_and(|n| n.ends_with("After"))
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(served_name(port).await, "PyBall – Management After");
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("name = \"After\"")
    );
    task.abort();
}
