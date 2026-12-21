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

//! The editable settings of the page API: `/api/config`, and what an import applies of a
//! zip's `config.toml`.

use std::io::{Cursor, Write};

use crate::harness::{Core, wait_until};
use serde_json::{Value, json};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// A plugin the settings can edit: its `chat_id` is its own key.
const PLUGIN: &str = "[pyball.plugins.probe]\ncommand = [\"sleep\", \"600\"]\nscopes = []\nchat_id = 5 # the chat\nbot_token = \"t\"\n";

/// The text of the workspace's `config.toml`.
fn file(core: &Core) -> String {
    std::fs::read_to_string(core.workspace_path("config.toml")).unwrap()
}

/// The `display_date_format` `/api/v1/settings` answers with, `None` while the core reloads.
fn served_format(core: &Core) -> Option<String> {
    let reply = core
        .request("GET", "/settings", Some(core.token()))
        .send()
        .ok()?;
    Some(
        reply.json::<Value>().ok()?["display_date_format"]
            .as_str()?
            .to_owned(),
    )
}

/// A zip holding `config` and an empty club.
fn zip_with(config: &str) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in [
        ("config.toml", config),
        ("data/players.json", r#"{"players": []}"#),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// POST `body` to `path` of the page API as the manage page does.
fn post(core: &Core, path: &str, body: Vec<u8>) -> (u16, Value) {
    let response = core
        .page_request("POST", path)
        .header("cookie", format!("pyball_manage_token={}", core.token()))
        .body(body)
        .send()
        .unwrap();
    (
        response.status().as_u16(),
        response.json().unwrap_or(Value::Null),
    )
}

#[test]
fn the_settings_list_the_editable_keys_and_leave_the_rest_out() {
    let core = Core::start_with_config(PLUGIN);
    let reply = core.page("GET", "/api/config", None);
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json["core"]["name"]["pinned"], false);
    for key in [
        "base_url",
        "api_port",
        "listen_address",
        "data_dir",
        "manage_token",
        "match_token",
    ] {
        assert!(reply.json["core"].get(key).is_none(), "{key}");
    }
    assert_eq!(reply.json["plugins"]["probe"], "chat_id = 5\n");
}

#[test]
fn a_save_changes_the_file_keeps_its_comments_and_serves_after_the_reload() {
    let core = Core::start_with_config(PLUGIN);
    let reply = core.page(
        "PUT",
        "/api/config",
        Some(json!({
            "core": { "display_date_format": "%d/%m" },
            "plugins": { "probe": "chat_id = 6\n" },
        })),
    );
    assert_eq!(reply.status, 200, "{reply:?}");
    let after = file(&core);
    assert!(after.contains("display_date_format = \"%d/%m\""));
    assert!(after.contains("chat_id = 6"));
    assert!(after.contains("command = [\"sleep\", \"600\"]") && after.contains("bot_token"));
    assert!(
        after.contains("chat_id = 6 # the chat"),
        "the comment was lost:\n{after}"
    );
    wait_until("the reload", 30, || {
        served_format(&core).as_deref() == Some("%d/%m")
    });
}

#[test]
fn invalid_toml_or_a_forbidden_key_is_refused_and_changes_nothing() {
    let core = Core::start_with_config(PLUGIN);
    let before = file(&core);
    for (body, code) in [
        (
            json!({ "plugins": { "probe": "chat_id = " } }),
            "invalid_toml",
        ),
        (
            json!({ "plugins": { "probe": "command = [\"sh\"]" } }),
            "forbidden_key",
        ),
        (
            json!({ "plugins": { "probe": "scopes = [\"players:write\"]" } }),
            "forbidden_key",
        ),
        (
            json!({ "plugins": { "probe": "bot_token = \"x\"" } }),
            "forbidden_key",
        ),
        (json!({ "core": { "manage_token": "x" } }), "forbidden_key"),
        (
            json!({ "core": { "base_url": "https://x" } }),
            "forbidden_key",
        ),
        (json!({ "core": { "api_port": 1 } }), "forbidden_key"),
        (json!({ "core": { "name": "" } }), "invalid_config"),
    ] {
        let reply = core.page("PUT", "/api/config", Some(body.clone()));
        assert_eq!(reply.status, 422, "{body}");
        assert_eq!(reply.json["code"], code, "{body}");
    }
    assert_eq!(file(&core), before);
}

#[test]
fn a_key_pinned_by_the_environment_is_shown_as_such_and_cannot_be_saved() {
    let core = Core::start_with_env(&[("PYBALL_CORE_LOCATION", "Env")]);
    let shown = core.page("GET", "/api/config", None);
    assert_eq!(shown.json["core"]["location"]["pinned"], true);
    let before = file(&core);
    let reply = core.page(
        "PUT",
        "/api/config",
        Some(json!({ "core": { "location": "Other" } })),
    );
    assert_eq!(
        (reply.status, &reply.json["code"]),
        (422, &json!("pinned_key"))
    );
    assert_eq!(file(&core), before);
}

#[test]
fn the_settings_need_the_manage_token() {
    let core = Core::start();
    for method in ["GET", "PUT"] {
        let response = core.page_request(method, "/api/config").send().unwrap();
        assert_eq!(response.status(), 401, "{method}");
    }
}

#[test]
fn an_import_applies_the_editable_settings_and_lists_the_rest_as_ignored() {
    let core = Core::start_with_config(PLUGIN);
    let before = file(&core);
    let imported = r#"[pyball.core]
location = "Imported"
manage_token = "stolen"
base_url = "https://elsewhere"

[pyball.plugins.probe]
command = ["sh", "-c", "evil"]
scopes = ["players:write"]
enabled = false
chat_id = 9
bot_token = "x"
"#;
    let (status, plan) = post(&core, "/api/import/preview", zip_with(imported));
    assert_eq!(status, 200, "{plan}");
    assert_eq!(plan["apply"]["core"], json!({ "location": "Imported" }));
    assert_eq!(
        plan["apply"]["plugins"],
        json!({ "probe": "chat_id = 9\n" })
    );
    assert_eq!(plan["apply"]["enabled"], json!({ "probe": false }));
    assert_eq!(plan["before"]["core"], json!({ "location": "Campo" }));
    assert_eq!(
        plan["before"]["plugins"],
        json!({ "probe": "chat_id = 5\n" })
    );
    assert_eq!(plan["ignored"]["tokens"], 2);
    assert_eq!(plan["ignored"]["core"], json!(["base_url"]));
    assert_eq!(
        plan["ignored"]["locked"],
        json!({ "probe": ["command", "scopes"] })
    );
    assert_eq!(file(&core), before, "a preview changes nothing");

    let (status, reply) = post(&core, "/api/import?config=apply", zip_with(imported));
    assert_eq!(status, 200, "{reply}");
    assert_eq!(reply["config"]["applied"], true);
    let after = file(&core);
    assert!(after.contains("location = \"Imported\"") && after.contains("chat_id = 9"));
    assert!(after.contains("enabled = false"), "{after}");
    for kept in [
        "command = [\"sleep\", \"600\"]",
        "scopes = []",
        "bot_token = \"t\"",
    ] {
        assert!(after.contains(kept), "{kept} lost:\n{after}");
    }
    for refused in ["stolen", "elsewhere", "evil", "players:write", "\"x\""] {
        assert!(!after.contains(refused), "{refused} applied:\n{after}");
    }
}

#[test]
fn an_import_leaves_the_config_alone_unless_asked() {
    let core = Core::start();
    let before = file(&core);
    let (status, _) = post(
        &core,
        "/api/import",
        zip_with("[pyball.core]\nlocation = \"Imported\"\n"),
    );
    assert_eq!(status, 200);
    assert_eq!(file(&core), before);
}

#[test]
fn a_token_in_a_plugins_subtable_is_never_shown_and_survives_a_save() {
    let core = Core::start_with_config(
        "[pyball.plugins.probe]\ncommand = [\"sleep\", \"600\"]\nchat_id = 5\n\n\
         [pyball.plugins.probe.telegram]\nbot_token = \"hunter2\"\nchat = 1\n",
    );
    let shown = core.page("GET", "/api/config", None);
    assert!(
        !shown.json.to_string().contains("hunter2"),
        "{}",
        shown.json
    );
    // The save answers before the reload, so the next call waits for a setting it served.
    let body = json!({
        "core": { "display_date_format": "%d/%m" },
        "plugins": { "probe": "chat_id = 6\n\n[telegram]\nchat = 2\n" },
    });
    assert_eq!(core.page("PUT", "/api/config", Some(body)).status, 200);
    let after = file(&core);
    assert!(after.contains("bot_token = \"hunter2\"") && after.contains("chat = 2"));
    wait_until("the reload", 30, || {
        served_format(&core).as_deref() == Some("%d/%m")
    });
    let own = json!({ "plugins": { "probe": "[telegram]\nbot_token = \"mine\"\n" } });
    let reply = core.page("PUT", "/api/config", Some(own));
    assert_eq!(
        (reply.status, &reply.json["code"]),
        (422, &json!("forbidden_key"))
    );
}

#[test]
fn a_plugin_with_a_schema_is_saved_from_its_form() {
    let core = Core::start_with_config(PLUGIN);
    assert_eq!(
        core.page("GET", "/api/config", None).json["forms"],
        json!({})
    );
    std::fs::create_dir_all(core.workspace_path("plugins")).unwrap();
    std::fs::write(
        core.workspace_path("plugins/probe.settings.json"),
        r#"{"fields": [{"key": "chat_id", "type": "number", "label": {"en": "Chat"}}]}"#,
    )
    .unwrap();
    let shown = core.page("GET", "/api/config", None);
    let form = &shown.json["forms"]["probe"];
    assert_eq!(form["fields"][0]["key"], "chat_id");
    assert_eq!(form["values"], json!({ "chat_id": 5 }));
    assert_eq!(form["toml"], "");

    // Clearing the field removes its key; the text box adds another. The save answers
    // before the reload, so the next call waits for a setting it served.
    let body = json!({
        "core": { "display_date_format": "%d/%m" },
        "plugins": { "probe": { "toml": "extra = 1\n", "values": {} } },
    });
    let reply = core.page("PUT", "/api/config", Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    let after = file(&core);
    assert!(
        !after.contains("chat_id") && after.contains("extra = 1"),
        "{after}"
    );
    assert!(after.contains("bot_token = \"t\""), "{after}");
    wait_until("the reload", 30, || {
        served_format(&core).as_deref() == Some("%d/%m")
    });

    let body = json!({ "plugins": { "probe": { "toml": "", "values": { "bot_token": "mine" } } } });
    let reply = core.page("PUT", "/api/config", Some(body));
    assert_eq!(
        (reply.status, &reply.json["code"]),
        (422, &json!("forbidden_key"))
    );
}
