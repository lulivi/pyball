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

//! The page API that exports and imports `data/`: `/api/export`, `/api/export/secrets` and
//! `/api/import`.

use std::io::{Cursor, Read, Write};

use pyball_contract::Core;
use reqwest::blocking::Response;
use serde_json::{Value, json};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// `path`, as the manage page asks for it.
fn download(core: &Core, path: &str) -> Response {
    core.page_request("GET", path)
        .header("cookie", format!("pyball_manage_token={}", core.token()))
        .send()
        .unwrap()
}

/// What `name` holds in the zip `bytes`, if it is in it.
fn entry(bytes: &[u8], name: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    zip.by_name(name).ok()?.read_to_string(&mut text).unwrap();
    Some(text)
}

/// `POST /api/import` of `body`, as the manage page does.
fn upload(core: &Core, body: Vec<u8>) -> (u16, Value) {
    let response = core
        .page_request("POST", "/api/import")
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
fn the_export_has_the_data_and_no_secret() {
    let core = Core::start();
    let response = download(&core, "/api/export");
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "application/zip");
    let bytes = response.bytes().unwrap();
    let players = std::fs::read_to_string(core.data_path("players.json")).unwrap();
    assert_eq!(entry(&bytes, "data/players.json").unwrap(), players);
    let config = entry(&bytes, "config.toml").unwrap();
    let active: Vec<_> = config.lines().filter(|l| !l.starts_with('#')).collect();
    for secret in ["token", "base_url", "api_port", "command", "scopes"] {
        assert!(
            !active.iter().any(|l| l.contains(secret)),
            "{secret} in {config}"
        );
    }
    assert!(config.contains("# manage_token = \"\""));
    assert!(config.contains("name"));
}

#[test]
fn the_export_with_secrets_has_the_whole_config() {
    let core = Core::start();
    let bytes = download(&core, "/api/export/secrets").bytes().unwrap();
    let whole = std::fs::read_to_string(core.workspace_path("config.toml")).unwrap();
    assert_eq!(entry(&bytes, "config.toml").unwrap(), whole);
    assert!(whole.contains("manage_token"));
}

#[test]
fn the_export_and_the_import_need_the_manage_token() {
    let core = Core::start();
    for (method, path) in [
        ("GET", "/api/export"),
        ("GET", "/api/export/secrets"),
        ("POST", "/api/import"),
    ] {
        let response = core.page_request(method, path).send().unwrap();
        assert_eq!(response.status(), 401, "{method} {path}");
    }
}

#[test]
fn an_import_restores_the_exported_data_and_backs_up_the_current_one() {
    let core = Core::start();
    let exported = download(&core, "/api/export").bytes().unwrap().to_vec();
    let players = core.data("players.json");
    core.write_data("players.json", &json!({ "players": [] }));
    let (status, reply) = upload(&core, exported);
    assert_eq!(status, 200);
    assert_eq!(core.data("players.json"), players);
    let backup = reply["backup"].as_str().unwrap();
    assert!(core.data_path(&format!("backups/{backup}")).exists());
}

#[test]
fn a_malicious_or_malformed_zip_is_refused_and_leaves_the_data_untouched() {
    let core = Core::start();
    let players = core.data("players.json");
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("data/../../evil", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"x").unwrap();
    let traversal = zip.finish().unwrap().into_inner();
    for body in [traversal, b"not a zip".to_vec()] {
        let (status, reply) = upload(&core, body);
        assert_eq!(status, 422);
        assert_eq!(reply["code"], "invalid_archive");
    }
    assert_eq!(core.data("players.json"), players);
    assert!(!core.data_path("backups").exists());
}

#[test]
fn an_import_accepts_a_meetup_saved_before_capacities_existed() {
    let core = Core::start();
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in [
        ("data/players.json", r#"{"players": []}"#),
        (
            "data/meetups/2020-01-01T20:00.json",
            r#"{"id": "11111111-1111-4111-8111-111111111111", "date": "2020-01-01T20:00"}"#,
        ),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    let (status, reply) = upload(&core, zip.finish().unwrap().into_inner());
    assert_eq!(status, 200, "{reply}");
}
