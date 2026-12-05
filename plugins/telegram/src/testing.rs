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

//! A stand-in Telegram Bot API for the tests: it records every call and answers from a
//! queue, or with success.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::bot::Bot;

/// One call the bot made.
#[derive(Debug, Clone)]
pub struct Call {
    /// The Bot API method, such as `sendMessage`.
    pub method: String,
    /// The request body, as sent.
    pub body: Vec<u8>,
}

impl Call {
    /// The body as JSON.
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
}

/// The recorded calls and the queued answers, by method.
#[derive(Default)]
struct Shared {
    /// Every call, in order.
    calls: Vec<Call>,
    /// The answers still to give, as status and JSON, by method.
    replies: HashMap<String, VecDeque<(u16, Value)>>,
    /// The id of the last message sent.
    last_message: i64,
}

/// A Bot API listening on a local port.
pub struct FakeBot {
    /// Where it listens.
    url: String,
    /// What it recorded and has to say.
    shared: Arc<Mutex<Shared>>,
}

impl FakeBot {
    /// Start listening on a free local port.
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Mutex::new(Shared::default()));
        let state = Arc::clone(&shared);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let state = Arc::clone(&state);
                std::thread::spawn(move || serve(stream, &state));
            }
        });
        Self { url, shared }
    }

    /// A bot of this API, with the token `t`.
    pub fn bot(&self) -> Bot {
        Bot::new(&self.url, "1:t")
    }

    /// Answer the next call to `method` with `status` and the JSON `reply`.
    pub fn reply(&self, method: &str, status: u16, reply: Value) {
        let mut shared = self.shared.lock().unwrap();
        shared
            .replies
            .entry(method.to_owned())
            .or_default()
            .push_back((status, reply));
    }

    /// The calls to `method`, in order.
    pub fn calls(&self, method: &str) -> Vec<Call> {
        let shared = self.shared.lock().unwrap();
        shared
            .calls
            .iter()
            .filter(|c| c.method == method)
            .cloned()
            .collect()
    }
}

/// Read one request from `stream`, record it and answer it.
fn serve(mut stream: std::net::TcpStream, shared: &Mutex<Shared>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let path = line
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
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
    let method = path.rsplit('/').next().unwrap_or_default().to_owned();

    let (status, reply) = {
        let mut shared = shared.lock().unwrap();
        shared.calls.push(Call {
            method: method.clone(),
            body,
        });
        let queued = shared
            .replies
            .get_mut(&method)
            .and_then(VecDeque::pop_front);
        queued.unwrap_or_else(|| {
            let result = match method.as_str() {
                "sendMessage" => {
                    shared.last_message += 1;
                    json!({ "message_id": shared.last_message, "chat": { "id": 0 } })
                }
                "getUpdates" => json!([]),
                _ => json!(true),
            };
            (200, json!({ "ok": true, "result": result }))
        })
    };
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{reply}",
        reply.len()
    );
}
