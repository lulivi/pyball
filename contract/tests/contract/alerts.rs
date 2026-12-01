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

//! The `alerts` area: with `[pyball.alerts.telegram]` the core itself, with no plugin
//! running, posts to the chat when it starts and stops and when a plugin stops, once per
//! plugin however often it crashes. The text of an alert beyond what these tests check,
//! such as where in the core it was raised, is the core's own.

use std::fs;
use std::thread::sleep;
use std::time::Duration;

use pyball_contract::{Core, FakeTelegram, wait_until};
use serde_json::json;

#[test]
fn the_core_posts_to_the_chat_when_it_starts_and_stops() {
    let telegram = FakeTelegram::start();
    let core = Core::start_with_config(&alerts(&telegram));
    wait_until("the startup alert", 20, || !telegram.requests().is_empty());
    let (path, body) = &telegram.requests()[0];
    assert_eq!(path, "/bottok/sendMessage");
    assert_eq!(body["chat_id"], json!(-100));
    assert_eq!(body["message_thread_id"], json!(7));
    assert_eq!(body["parse_mode"], json!("MarkdownV2"));
    assert!(telegram.texts()[0].contains("arrancado"), "{body}");

    drop(core);

    let texts = telegram.texts();
    assert!(
        texts.last().unwrap().contains("PyBall detenido."),
        "{texts:#?}"
    );
}

#[test]
fn a_crash_loop_gives_one_alert_with_how_the_plugin_ended_and_its_last_output() {
    let telegram = FakeTelegram::start();
    let plugin = r#"
[pyball.plugins.crasher]
command = ["sh", "-c", "echo run >> runs.txt; echo before; echo boom here; exit 3"]
"#;
    let core = Core::start_with_config(&format!("{}{plugin}", alerts(&telegram)));
    let runs = core.workspace_path("runs.txt");
    wait_until("three runs", 30, || {
        fs::read_to_string(&runs).is_ok_and(|text| text.lines().count() >= 3)
    });
    sleep(Duration::from_secs(1));

    let crashes: Vec<String> = telegram
        .texts()
        .into_iter()
        .filter(|text| text.contains("crasher"))
        .collect();
    assert_eq!(crashes.len(), 1, "{crashes:#?}");
    assert!(
        crashes[0].contains("Plugin crasher exited with code 3"),
        "{crashes:#?}"
    );
    assert!(crashes[0].contains("before\nboom here"), "{crashes:#?}");
}

fn alerts(telegram: &FakeTelegram) -> String {
    format!(
        r#"
[pyball.alerts.telegram]
bot_token = "tok"
chat_id = -100
message_thread_id = 7
api_url = "{}"
"#,
        telegram.url()
    )
}
