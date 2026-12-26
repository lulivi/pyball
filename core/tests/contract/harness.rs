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

//! Harness of the contract suite: starts the core under test on a temporary workspace and
//! talks to it only over HTTP and through its `data/` files.
//!
//! The core is this crate's `pyball` binary, run with the workspace as its working
//! directory, where it reads `./config.toml` and serves on its `api_port`.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use reqwest::Method;
use reqwest::blocking::{Client, Response};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The closed meetup in the fixture, with its classic match already played.
pub const CLOSED_MEETUP: &str = "10000000-0000-4000-8000-000000000001";

/// The id of fixture player `n`: 1 to 12 are regulars, 13 and 14 substitutes.
pub fn player(n: u32) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

/// An open meetup on 2 December 2026 at 20:00, for `data/meetups/20261202T2000.json`,
/// whose players 1 to 9 make `teams` teams of three, player 1 in goal; with `played`, its
/// first match, A against B, is won 1-0 by A.
pub fn open_meetup(teams: usize, played: bool) -> Value {
    let teams: Vec<Value> = (0..teams)
        .map(|t| {
            let ids: Vec<String> = (1..=3).map(|n| player(t as u32 * 3 + n)).collect();
            let goalkeeper = if t == 0 {
                json!(player(1))
            } else {
                Value::Null
            };
            let label = ["A", "B", "C"][t];
            json!({ "name": label, "players": ids, "goalkeeper": goalkeeper })
        })
        .collect();
    let players: Vec<Value> = teams
        .iter()
        .flat_map(|t| t["players"].as_array().unwrap().clone())
        .collect();
    let result = json!({ "score_a": 1, "score_b": 0, "events": [] });
    json!({
        "id": "10000000-0000-4000-8000-000000000002", "date": "2026-12-02T20:00:00",
        "location": "Campo", "players": players, "teams": teams,
        "matches": if played {
            json!([{ "teams_playing": ["A", "B"], "result": result }])
        } else {
            json!([])
        },
        "closed": false, "capacity": 10, "substitute_search": false,
    })
}

/// Assert `reply` is a refusal with `status`, `code` and `params`, what the pages word.
pub fn assert_error(reply: &Reply, status: u16, code: &str, params: Value) {
    assert_eq!(
        (reply.status, &reply.json),
        (status, &json!({ "code": code, "params": params })),
        "{reply:?}"
    );
}

/// Assert `reply` is a body the page API could not read: a 422 whose problem is `kind`
/// at `loc`.
pub fn assert_validation_error(reply: &Reply, loc: &Value, kind: &str) {
    assert_error(
        reply,
        422,
        "invalid_field",
        json!({ "loc": loc, "type": kind }),
    );
}

/// A core running on its own workspace, stopped when dropped.
pub struct Core {
    /// The core's process.
    child: Child,
    /// The core's plugin API URL, `http://127.0.0.1:<port>/api/v1`.
    base: String,
    /// The core's manage token, unique to this core.
    token: String,
    /// The HTTP client the calls go through.
    client: Client,
    /// The core's working directory, with its `config.toml` and `data/`, removed when dropped.
    workspace: TempDir,
}

/// The status and JSON body of a response; the body is `Null` when it is not JSON.
#[derive(Debug)]
pub struct Reply {
    /// The HTTP status code.
    pub status: u16,
    /// The JSON body, `Null` when it is not JSON.
    pub json: Value,
}

impl Core {
    /// Start a core on a fresh copy of `fixtures/club`, retrying when its port was taken.
    pub fn start() -> Self {
        Self::start_with("", &[], "")
    }

    /// Start a core like [`Core::start`], with `events` as its `data/events.jsonl`.
    pub fn start_with_events(events: &str) -> Self {
        Self::start_with(events, &[], "")
    }

    /// Start a core like [`Core::start`], with `env` set for it, such as a `PYBALL_*`
    /// override of its `config.toml`.
    pub fn start_with_env(env: &[(&str, &str)]) -> Self {
        Self::start_with("", env, "")
    }

    /// Start a core like [`Core::start`], with `tables` appended to its `config.toml`, such
    /// as `[pyball.plugins.<name>]` or `[pyball.alerts.telegram]`.
    pub fn start_with_config(tables: &str) -> Self {
        Self::start_with("", &[], tables)
    }

    /// Start a core, retrying [`Core::try_start`] up to three times.
    fn start_with(events: &str, env: &[(&str, &str)], tables: &str) -> Self {
        let mut last = String::new();
        for _ in 0..3 {
            match Self::try_start(events, env, tables) {
                Ok(core) => return core,
                Err(log) => last = log,
            }
        }
        panic!("the core did not start:\n{last}");
    }

    /// Call `template` (an `openapi.json` path, with `{...}` filled from `params` in
    /// order, and an optional `?query`) and check a JSON reply against its schema.
    pub fn call(
        &self,
        method: &str,
        template: &str,
        params: &[&str],
        body: Option<Value>,
    ) -> Reply {
        let mut path = template.to_owned();
        for param in params {
            let start = path.find('{').expect("more params than placeholders");
            let end = start + path[start..].find('}').unwrap();
            path.replace_range(start..=end, param);
        }
        let mut request = self.request(method, &path, Some(&self.token));
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().expect("request failed");
        let status = response.status().as_u16();
        let json = response.json().unwrap_or(Value::Null);
        PLUGIN_API.check(method, template.split('?').next().unwrap(), status, &json);
        Reply { status, json }
    }

    /// A raw request to `path` under `/api/v1`, with `token` as bearer if any.
    pub fn request(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
    ) -> reqwest::blocking::RequestBuilder {
        let method = Method::from_bytes(method.as_bytes()).unwrap();
        let request = self.client.request(method, format!("{}{path}", self.base));
        match token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    /// Call `path` of the page API, `/api/...`, as the `/manage` page does: with the manage
    /// token's cookie and an optional JSON body, and check the reply against its schema.
    pub fn page(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        let cookie = format!("pyball_manage_token={}", self.token);
        self.page_with_cookie(method, path, &cookie, body).0
    }

    /// Call `path` of the page API like [`Core::page`], with `cookie` as its `Cookie` header;
    /// the `name=value` of the cookie the reply sets, if any, comes along.
    pub fn page_with_cookie(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        body: Option<Value>,
    ) -> (Reply, Option<String>) {
        let mut request = self
            .page_request(method, path)
            .header(reqwest::header::COOKIE, cookie);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().expect("request failed");
        let status = response.status().as_u16();
        let set = response.headers().get(reqwest::header::SET_COOKIE);
        let set = set.map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
        let json = response.json().unwrap_or(Value::Null);
        let template = PAGE_API.template(path.split('?').next().unwrap());
        PAGE_API.check(method, template, status, &json);
        (Reply { status, json }, set)
    }

    /// A raw request to `path` of the page API, with no credentials.
    pub fn page_request(&self, method: &str, path: &str) -> reqwest::blocking::RequestBuilder {
        let method = Method::from_bytes(method.as_bytes()).unwrap();
        let root = self.base.trim_end_matches("/api/v1");
        self.client.request(method, format!("{root}{path}"))
    }

    /// Send `method path` with `token` as bearer, if any, and check it is refused as a `401`
    /// with an `ErrorOut` body.
    pub fn assert_unauthorized(&self, method: &str, path: &str, token: Option<&str>) {
        let response = self
            .request(method, path, token)
            .send()
            .expect("request failed");
        assert_eq!(response.status(), 401, "{method} {path} with {token:?}");
        PLUGIN_API.check_ref("ErrorOut", &response.json().unwrap_or(Value::Null));
    }

    /// The URL of this core's `/api/v1`, as a plugin gets it in `PYBALL_API_URL`.
    pub fn api_url(&self) -> &str {
        &self.base
    }

    /// The path of `<relative>` in the workspace, the folder plugins run from.
    pub fn workspace_path(&self, relative: &str) -> PathBuf {
        self.workspace.path().join(relative)
    }

    /// The manage token of this core, which grants every scope.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Create a meetup at `date` with the club's defaults and return it.
    pub fn create_meetup(&self, date: &str) -> Value {
        let reply = self.call("POST", "/meetups", &[], Some(json!({ "date": date })));
        assert_eq!(reply.status, 201, "{reply:?}");
        reply.json
    }

    /// Open the event stream at `path` (`/events` with an optional query).
    pub fn events(&self, path: &str, last_event_id: Option<u64>) -> Events {
        let mut request = self
            .request("GET", path, Some(&self.token))
            .timeout(Duration::from_secs(10));
        if let Some(id) = last_event_id {
            request = request.header("Last-Event-ID", id.to_string());
        }
        let response = request.send().expect("request failed");
        assert_eq!(response.status(), 200);
        Events {
            reader: BufReader::new(response),
        }
    }

    /// Parse `data/<relative>` as JSON.
    pub fn data(&self, relative: &str) -> Value {
        let text = fs::read_to_string(self.data_dir().join(relative)).expect("missing data file");
        serde_json::from_str(&text).expect("data file is not JSON")
    }

    /// The file of `meetup` in `data/meetups/`, named after its date down to the minute.
    pub fn meetup_file(&self, meetup: &Value) -> Value {
        let date = meetup["date"].as_str().expect("meetup without date");
        self.data(&format!(
            "meetups/{}.json",
            date[..16].replace(['-', ':'], "")
        ))
    }

    /// Every event in `data/events.jsonl`, in order.
    pub fn event_log(&self) -> Vec<Value> {
        let text = fs::read_to_string(self.data_dir().join("events.jsonl")).unwrap_or_default();
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// Write `value` as `data/<relative>`, as a club's own data would hold it.
    pub fn write_data(&self, relative: &str, value: &Value) {
        let path = self.data_dir().join(relative);
        fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    }

    /// The path of `data/<relative>`, to check whether a file exists.
    pub fn data_path(&self, relative: &str) -> PathBuf {
        self.data_dir().join(relative)
    }

    /// The core's `data/` directory.
    fn data_dir(&self) -> PathBuf {
        self.workspace.path().join("data")
    }

    /// Start a core once, with its log as the error when it does not come up.
    fn try_start(events: &str, env: &[(&str, &str)], tables: &str) -> Result<Self, String> {
        let workspace = TempDir::new().unwrap();
        copy_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contract/fixtures/club"),
            &workspace.path().join("data"),
        );
        if !events.is_empty() {
            fs::write(workspace.path().join("data/events.jsonl"), events).unwrap();
        }
        // A token per core, so a core that lost the race for its port never answers as ours.
        let folder = workspace.path().file_name().unwrap().to_string_lossy();
        let token = format!("manage-0123456789-0123456789{folder}");
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let config = format!("{}\n{tables}", config(port, &token));
        fs::write(workspace.path().join("config.toml"), config).unwrap();
        let log_path = workspace.path().join("core.log");
        let log = File::create(&log_path).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_pyball"))
            .current_dir(workspace.path())
            .envs(env.iter().copied())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .process_group(0)
            .spawn()
            .expect("cannot run the pyball binary");
        let mut core = Core {
            child,
            base: format!("http://127.0.0.1:{port}/api/v1"),
            token,
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
            workspace,
        };
        let log = || fs::read_to_string(&log_path).unwrap_or_default();
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            if let Ok(Some(status)) = core.child.try_wait() {
                return Err(format!("the core exited with {status}:\n{}", log()));
            }
            let ready = core.request("GET", "/settings", Some(&core.token)).send();
            if ready.is_ok_and(|r| r.status().is_success()) {
                return Ok(core);
            }
            if Instant::now() > deadline {
                return Err(format!("the core did not answer in time:\n{}", log()));
            }
            sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Core {
    /// Stop the core's process group, and fail the test when the core ignored SIGTERM.
    fn drop(&mut self) {
        let group = self.child.id();
        signal_group("TERM", group);
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
            sleep(Duration::from_millis(50));
        }
        let stopped = self.child.try_wait().ok().flatten().is_some();
        // Usually the group is gone by now; this reaps whatever ignored SIGTERM.
        signal_group("KILL", group);
        let _ = self.child.kill();
        let _ = self.child.wait();
        // A core killed this way loses what it writes on the way out, its coverage too.
        if !stopped && !std::thread::panicking() {
            panic!("the core did not stop within 10 s of SIGTERM");
        }
    }
}

/// Send `signal` to process group `group` with the shell's `kill`: slim images have no
/// `kill` binary.
fn signal_group(signal: &str, group: u32) {
    let _ = Command::new("sh")
        .arg("-c")
        .arg(format!("kill -{signal} -{group}"))
        .stderr(Stdio::null())
        .status();
}

/// Wait up to `seconds` for `done`, polling, and panic naming `what` if it never holds.
pub fn wait_until(what: &str, seconds: u64, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        sleep(Duration::from_millis(50));
    }
}

/// A stand-in for the Telegram Bot API: it answers every request `{"ok": true}` and keeps
/// each one's path and JSON body, in arrival order.
pub struct FakeTelegram {
    /// The URL it listens on.
    url: String,
    /// Every `(path, body)` received, shared with the listening thread.
    requests: Arc<Mutex<Vec<(String, Value)>>>,
}

impl FakeTelegram {
    /// Listen on a free local port, in a background thread.
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Some(request) = answer(stream) {
                    kept.lock().unwrap().push(request);
                }
            }
        });
        FakeTelegram { url, requests }
    }

    /// The URL to give as `api_url`.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Every `(path, body)` received so far.
    pub fn requests(&self) -> Vec<(String, Value)> {
        self.requests.lock().unwrap().clone()
    }

    /// The `text` of every message received so far.
    pub fn texts(&self) -> Vec<String> {
        self.requests()
            .iter()
            .map(|(_, body)| body["text"].as_str().unwrap_or_default().to_owned())
            .collect()
    }
}

/// Read one HTTP request from `stream`, answer it, and return its path and JSON body.
fn answer(stream: TcpStream) -> Option<(String, Value)> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let path = line.split_whitespace().nth(1)?.to_owned();
    let mut length = 0;
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let header = line.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    let reply = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\n\
                 Connection: close\r\n\r\n{\"ok\":true}";
    reader.get_mut().write_all(reply.as_bytes()).ok()?;
    Some((path, serde_json::from_slice(&body).unwrap_or(Value::Null)))
}

/// An open server-sent event stream.
pub struct Events {
    /// The stream's response, read line by line.
    reader: BufReader<Response>,
}

impl Events {
    /// The next event's JSON data, checked against its `id:` and `event:` fields.
    pub fn next_event(&mut self) -> Value {
        let (mut id, mut kind, mut data): (_, Option<String>, Option<String>) = (None, None, None);
        loop {
            let mut line = String::new();
            assert!(
                self.reader
                    .read_line(&mut line)
                    .expect("stream read failed")
                    > 0,
                "stream ended"
            );
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if let Some(data) = data.take() {
                    let event: Value = serde_json::from_str(&data).unwrap();
                    PLUGIN_API.check_ref("EventOut", &event);
                    assert_eq!(id, Some(event["id"].to_string()), "SSE id of {event}");
                    assert_eq!(
                        kind.as_deref(),
                        event["type"].as_str(),
                        "SSE event of {event}"
                    );
                    return event;
                }
            } else if let Some(value) = line.strip_prefix("id: ") {
                id = Some(value.to_owned());
            } else if let Some(value) = line.strip_prefix("event: ") {
                kind = Some(value.to_owned());
            } else if let Some(value) = line.strip_prefix("data: ") {
                data = Some(value.to_owned());
            }
        }
    }
}

/// An OpenAPI document replies are checked against.
struct Document {
    /// Its path in the repository, named when a reply does not match it.
    name: &'static str,
    /// Its JSON.
    json: Value,
}

/// The plugin API's schema, `plugins/openapi.json`.
static PLUGIN_API: LazyLock<Document> = LazyLock::new(|| {
    Document::new(
        "plugins/openapi.json",
        include_str!("../../../plugins/openapi.json"),
    )
});

/// The page API's schema, `web/openapi.json`.
static PAGE_API: LazyLock<Document> = LazyLock::new(|| {
    Document::new(
        "web/openapi.json",
        include_str!("../../../web/openapi.json"),
    )
});

impl Document {
    /// The document `name`, parsed from `text`.
    fn new(name: &'static str, text: &str) -> Self {
        let json = serde_json::from_str(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        Self { name, json }
    }

    /// The path template `path` is called through: `path` itself if listed, else the one
    /// whose `{...}` segments stand for its segments.
    fn template<'a>(&'a self, path: &'a str) -> &'a str {
        let paths = self.json["paths"].as_object().unwrap();
        if paths.contains_key(path) {
            return path;
        }
        let segments: Vec<&str> = path.split('/').collect();
        let matches = |template: &str| {
            let parts: Vec<&str> = template.split('/').collect();
            parts.len() == segments.len()
                && parts
                    .iter()
                    .zip(&segments)
                    .all(|(t, s)| t == s || t.starts_with('{'))
        };
        let found = paths.keys().find(|template| matches(template));
        found.unwrap_or_else(|| panic!("{path} is not in {}", self.name))
    }

    /// Check `body` against the schema this document gives for its `status`, if any.
    fn check(&self, method: &str, path: &str, status: u16, body: &Value) {
        let operation = &self.json["paths"][path][method.to_lowercase()];
        assert!(
            !operation.is_null(),
            "{method} {path} is not in {}",
            self.name
        );
        let response = &operation["responses"][status.to_string()];
        assert!(
            !response.is_null(),
            "{method} {path} {status} is not in {}",
            self.name
        );
        let schema = &response["content"]["application/json"]["schema"];
        if !schema.is_null() {
            self.validate(schema, body, &format!("{method} {path} {status}"));
        }
    }

    /// Check `body` against this document's component schema `name`.
    fn check_ref(&self, name: &str, body: &Value) {
        let schema = json!({ "$ref": format!("#/components/schemas/{name}") });
        self.validate(&schema, body, name);
    }

    /// Check `body` against `schema`, panicking with `what` when it does not match.
    fn validate(&self, schema: &Value, body: &Value, what: &str) {
        // The schema's $refs point into #/components, so it is validated with them beside it.
        let mut root = schema.clone();
        root["components"] = self.json["components"].clone();
        let validator = jsonschema::draft202012::new(&root).expect("invalid schema");
        if let Err(error) = validator.validate(body) {
            panic!("{what} does not match {}: {error}\n{body:#}", self.name);
        }
    }
}

/// The `config.toml` of a contract core, listening on `port` with `token` as its manage token.
fn config(port: u16, token: &str) -> String {
    format!(
        r#"[pyball.core]
location = "Campo"
name = "Contrato"
default_week_day = 3
default_hour = "20:00"
base_url = "http://localhost"
team_colors = ["white", "black", "red"]
locale = "en_US.UTF-8"
display_date_format = "%Y-%m-%d %H:%M"
data_dir = "data"
api_port = {port}
match_token = "scoreboard"
manage_token = "{token}"
meetup_capacity = 10
"#
    )
}

/// Copy the directory tree `from` into `to`.
fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "does not match plugins/openapi.json")]
    fn a_body_off_the_schema_fails() {
        let body = json!([{ "id": 1, "name": "Ana" }]);
        PLUGIN_API.check("GET", "/players", 200, &body);
    }

    #[test]
    fn a_body_on_the_schema_passes() {
        let body =
            json!([{ "id": player(1), "name": "Ana", "group": "regular", "position": null }]);
        PLUGIN_API.check("GET", "/players", 200, &body);
    }

    #[test]
    fn a_page_path_is_checked_through_its_template() {
        assert_eq!(
            PAGE_API.template("/api/meetups/2026-12-02T20:00/teams"),
            "/api/meetups/{date}/teams"
        );
        assert_eq!(
            PAGE_API.template("/api/meetups/active"),
            "/api/meetups/active"
        );
    }

    #[test]
    #[should_panic(expected = "does not match web/openapi.json")]
    fn a_page_reply_with_an_undocumented_field_fails() {
        let body = json!({ "display_date_format": "%d", "locale": "es_ES", "theme": "dark" });
        PAGE_API.check("GET", "/api/settings", 200, &body);
    }
}
