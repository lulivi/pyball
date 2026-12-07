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

//! The `plugins` area: the core starts each plugin `config.toml` declares from the
//! workspace, with its own token limited to its scopes, restarts it when it stops, and
//! stops it, its own children included, when the core stops.

use std::collections::HashMap;
use std::fs;

use pyball_contract::{Core, wait_until};
use serde_json::json;

#[test]
fn a_plugin_runs_from_the_workspace_with_its_name_url_and_own_token() {
    let core = Core::start_with_config(
        r#"[pyball.plugins.reader]
command = ["sh", "-c", "pwd > cwd.txt; env > env.txt.part; mv env.txt.part env.txt; exec sleep 300"]
scopes = ["players:read"]
"#,
    );
    let env_file = core.workspace_path("env.txt");
    wait_until("the plugin to start", 20, || env_file.exists());
    let env: HashMap<String, String> = fs::read_to_string(&env_file)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    assert_eq!(env["PYBALL_PLUGIN_NAME"], "reader");
    assert_eq!(env["PYBALL_API_URL"], core.api_url());
    let cwd = fs::read_to_string(core.workspace_path("cwd.txt")).unwrap();
    assert_eq!(
        fs::canonicalize(cwd.trim()).unwrap(),
        fs::canonicalize(core.workspace_path("")).unwrap()
    );

    let token = env["PYBALL_API_TOKEN"].as_str();
    assert_ne!(token, core.token());
    let status = |method: &str, path: &str| {
        let request = core.request(method, path, Some(token));
        let request = match method {
            "POST" => request.json(&json!({ "date": "2026-12-09T20:00:00" })),
            _ => request,
        };
        request.send().unwrap().status()
    };
    assert_eq!(status("GET", "/players"), 200);
    assert_eq!(status("GET", "/meetups"), 403);
    assert_eq!(status("POST", "/meetups"), 403);
}

#[test]
fn a_plugin_that_stops_is_started_again() {
    let core = Core::start_with_config(
        r#"[pyball.plugins.crasher]
command = ["sh", "-c", "echo run >> runs.txt; exit 1"]
"#,
    );
    let runs = core.workspace_path("runs.txt");
    wait_until("a restart", 20, || {
        fs::read_to_string(&runs).is_ok_and(|text| text.lines().count() >= 2)
    });
    assert_eq!(core.call("GET", "/settings", &[], None).status, 200);
}

#[test]
fn a_plugin_that_leaves_a_child_behind_is_started_again() {
    let core = Core::start_with_config(
        r#"[pyball.plugins.leaver]
command = ["sh", "-c", "sleep 300 & echo run >> runs.txt; exit 1"]
"#,
    );
    let runs = core.workspace_path("runs.txt");
    wait_until("a restart", 20, || {
        fs::read_to_string(&runs).is_ok_and(|text| text.lines().count() >= 2)
    });
}

#[test]
fn stopping_the_core_stops_each_plugin_with_its_children() {
    let core = Core::start_with_config(
        r#"[pyball.plugins.parent]
command = ["sh", "-c", "sleep 300 & echo $$ $! > pids.part; mv pids.part pids.txt; wait"]
"#,
    );
    let pids_file = core.workspace_path("pids.txt");
    wait_until("the plugin to start", 20, || pids_file.exists());
    let pids: Vec<String> = fs::read_to_string(&pids_file)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(pids.len(), 2);
    assert!(pids.iter().all(|pid| running(pid)));

    drop(core);

    wait_until("the plugin and its child to stop", 10, || {
        pids.iter().all(|pid| !running(pid))
    });
}

/// Whether process `pid` still runs: it exists and is no zombie waiting to be reaped.
fn running(pid: &str) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        !stat
            .rsplit_once(") ")
            .is_some_and(|(_, rest)| rest.starts_with('Z'))
    })
}
