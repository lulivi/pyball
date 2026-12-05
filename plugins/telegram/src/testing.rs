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

//! Stand-ins for the tests: a Telegram Bot API and a PyBall core that record every call
//! and answer from a queue or a table, and a [`Harness`] wiring both to the plugin.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pyball_client::{Api, Messages};
use serde_json::{Value, json};

use crate::bot::Bot;
use crate::callups::Callups;
use crate::config::{Chat, Config};
use crate::dates;
use crate::formatters::{Formatter, TABLES};

/// What a server answers a request with: status and body.
type Answer = (u16, Vec<u8>);

/// One request a stand-in server got.
#[derive(Debug, Clone)]
pub struct Request {
    /// The HTTP method.
    pub method: String,
    /// The path, with its query.
    pub path: String,
    /// The body, as sent.
    pub body: Vec<u8>,
}

impl Request {
    /// The body as JSON.
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
}

/// A server on a local port that records its requests and answers each with `handler`.
struct Server {
    /// Where it listens.
    url: String,
    /// Every request, in order.
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Server {
    /// Start listening on a free local port.
    fn start(handler: impl Fn(&Request) -> Answer + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (log, handler) = (Arc::clone(&requests), Arc::new(handler));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (log, handler) = (Arc::clone(&log), Arc::clone(&handler));
                std::thread::spawn(move || serve(stream, &log, &*handler));
            }
        });
        Self { url, requests }
    }

    /// The requests so far.
    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

/// Read one request from `stream`, record it and answer it.
fn serve(
    mut stream: std::net::TcpStream,
    log: &Mutex<Vec<Request>>,
    handler: &dyn Fn(&Request) -> Answer,
) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let mut words = line.split_whitespace();
    let (method, path) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let (method, path) = (method.to_owned(), path.to_owned());
    let mut length = 0;
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let request = Request { method, path, body };
    log.lock().unwrap().push(request.clone());
    let (status, body) = handler(&request);
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&body);
}

/// The answers a Bot API still has to give, as status and JSON, by method.
type Replies = Arc<Mutex<HashMap<String, VecDeque<(u16, Value)>>>>;

/// A Bot API.
pub struct FakeBot {
    /// The server.
    server: Server,
    /// The answers still to give.
    replies: Replies,
}

impl FakeBot {
    /// Start a Bot API that answers every call with success.
    pub fn start() -> Self {
        let replies: Replies = Arc::default();
        let (queued, sent) = (Arc::clone(&replies), Arc::new(Mutex::new(0)));
        let server = Server::start(move |request| {
            let method = method_of(request);
            let reply = queued
                .lock()
                .unwrap()
                .get_mut(&method)
                .and_then(VecDeque::pop_front);
            let (status, reply) = reply.unwrap_or_else(|| {
                let result = match method.as_str() {
                    "sendMessage" => {
                        let mut sent = sent.lock().unwrap();
                        *sent += 100;
                        json!({ "message_id": *sent, "chat": { "id": 0 } })
                    }
                    "getUpdates" => json!([]),
                    _ => json!(true),
                };
                (200, json!({ "ok": true, "result": result }))
            });
            (status, reply.to_string().into_bytes())
        });
        Self { server, replies }
    }

    /// A bot of this API, with the token `1:t`.
    pub fn bot(&self) -> Bot {
        Bot::new(&self.server.url, "1:t")
    }

    /// Answer the next call to `method` with `status` and the JSON `reply`.
    pub fn reply(&self, method: &str, status: u16, reply: Value) {
        self.replies
            .lock()
            .unwrap()
            .entry(method.to_owned())
            .or_default()
            .push_back((status, reply));
    }

    /// The calls to `method`, in order.
    pub fn calls(&self, method: &str) -> Vec<Request> {
        self.server
            .requests()
            .into_iter()
            .filter(|r| method_of(r) == method)
            .collect()
    }
}

/// The Bot API method a request calls: the last segment of `/bot<token>/<method>`.
fn method_of(request: &Request) -> String {
    request
        .path
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// A PyBall core: the plugin API, answering from a table of routes.
pub struct FakeCore {
    /// The server.
    server: Server,
    /// What each `METHOD path` (with its query) answers with.
    routes: Arc<Mutex<HashMap<String, Answer>>>,
}

impl FakeCore {
    /// Start a core that knows the players of [`players`] and nothing else.
    pub fn start() -> Self {
        let routes: Arc<Mutex<HashMap<String, Answer>>> = Arc::default();
        let table = Arc::clone(&routes);
        let server = Server::start(move |request| {
            let key = format!(
                "{} {}",
                request.method,
                request.path.trim_start_matches("/api/v1")
            );
            let found = table.lock().unwrap().get(&key).cloned();
            found.unwrap_or_else(|| (404, br#"{"code":"not_found","params":{}}"#.to_vec()))
        });
        let core = Self { server, routes };
        core.route("GET", "/players", players());
        core
    }

    /// Answer `METHOD path` with the JSON `body`.
    pub fn route(&self, method: &str, path: &str, body: Value) {
        self.bytes(method, path, body.to_string().into_bytes());
    }

    /// Answer `METHOD path` with `body` as it is.
    pub fn bytes(&self, method: &str, path: &str, body: Vec<u8>) {
        self.routes
            .lock()
            .unwrap()
            .insert(format!("{method} {path}"), (200, body));
    }

    /// Every call, as `METHOD path` with the query.
    pub fn calls(&self) -> Vec<String> {
        let requests = self.server.requests();
        requests
            .iter()
            .map(|r| format!("{} {}", r.method, r.path.trim_start_matches("/api/v1")))
            .collect()
    }
}

/// The first player of [`players`], a regular.
pub const LUIS: &str = "11111111-1111-4111-8111-111111111111";
/// The second player of [`players`], a substitute.
pub const SUB: &str = "22222222-2222-4222-8222-222222222222";
/// The date of [`meetup`], as PyBall writes it.
pub const DATE: &str = "2026-11-25T20:00:00";

/// The club's players, as the API answers them.
pub fn players() -> Value {
    json!([
        { "id": LUIS, "name": "Luis", "group": "regular", "position": null },
        { "id": SUB, "name": "Manu", "group": "substitute", "position": null },
    ])
}

/// A meetup as the API answers it, open with Luis signed up.
pub fn meetup() -> Value {
    json!({
        "id": "m1",
        "date": DATE,
        "location": "Campo",
        "capacity": 10,
        "substitute_search": false,
        "players": [LUIS],
        "teams": null,
        "matches": [],
        "closed": false,
    })
}

/// `meetup()` with `changes` laid over it.
pub fn meetup_with(changes: Value) -> Value {
    let mut base = meetup();
    for (key, value) in changes.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

/// The plugin over a fake core and a fake Bot API, with every chat configured and the
/// messages in Spanish.
pub struct Harness {
    /// The plugin API.
    pub core: FakeCore,
    /// The Bot API.
    pub telegram: FakeBot,
    /// The plugin's context.
    pub callups: Callups,
    /// Its data folder.
    dir: PathBuf,
}

impl Harness {
    /// A new harness with its own empty data folder.
    pub fn new() -> Self {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("telegram-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (core, telegram) = (FakeCore::start(), FakeBot::start());
        let chat = |chat_id, thread_id| Chat { chat_id, thread_id };
        let config = Config {
            api_url: format!("{}/api/v1", core.server.url),
            api_token: "tok".into(),
            bot_token: "1:t".into(),
            admins_ids: vec![1],
            regulars_meetups: chat(-10, Some(5)),
            substitutes_meetups: chat(-20, None),
            regulars_stats: chat(-30, Some(7)),
            data_dir: dir.clone(),
        };
        let fmt = Formatter {
            messages: Messages::load(TABLES, "es", &dir.join("lang")),
            date_format: "%Y-%m-%d %H:%M".into(),
            locale: dates::locale_of("C"),
        };
        let api = Api::new(&config.api_url, &config.api_token);
        let callups = Callups::new(telegram.bot(), api, config, fmt);
        Self {
            core,
            telegram,
            callups,
            dir,
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
