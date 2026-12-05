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

//! Client for PyBall's plugin API (`/api/v1`) and its event stream.

use std::io::{BufRead, BufReader, Read};
use std::marker::PhantomData;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::http::{Request, Response, StatusCode, request};
use ureq::{Agent, Body};

/// Every call a plugin makes to PyBall: its method, its path, the JSON body it sends (if
/// any, in parentheses) and what it answers with. The plugin sends requests only through
/// these, and its contract test checks each one against `plugins/openapi.json` with the
/// generated `check_endpoints`.
#[macro_export]
macro_rules! endpoints {
    ($($name:ident: $method:ident $path:literal $(($body:ty))? -> $out:ty;)*) => {
        $(
            pub const $name: $crate::Endpoint<$crate::endpoints!(@body $($body)?), $out> =
                $crate::Endpoint::new(stringify!($method), $path);
        )*

        /// Check every endpoint, with the body the plugin sends and the type it decodes.
        #[cfg(test)]
        pub fn check_endpoints(schema: &$crate::serde_json::Value) {
            $($crate::contract::check(schema, &$name);)*
        }
    };
    (@body) => { () };
    (@body $body:ty) => { $body };
}

/// One PyBall call, sending an `In` (`()` for no body) and answering with an `Out`.
pub struct Endpoint<In, Out> {
    /// The HTTP method, such as `GET`.
    pub method: &'static str,
    /// The path under the API base, with a `{meetup_id}` placeholder where it takes one.
    pub path: &'static str,
    /// Ties the endpoint to its body and answer types without holding either.
    types: PhantomData<fn(In) -> Out>,
}

impl<In, Out> Endpoint<In, Out> {
    /// An endpoint called with `method` on `path`.
    pub const fn new(method: &'static str, path: &'static str) -> Self {
        Self {
            method,
            path,
            types: PhantomData,
        }
    }

    /// The path with each `{name}` replaced by its value in `vars` and the `query` after
    /// it, and how errors name the call.
    fn at(&self, vars: &[(&str, &str)], query: &[(&str, &str)]) -> (String, String) {
        let mut path = self.path.to_owned();
        for (name, value) in vars {
            path = path.replace(&format!("{{{name}}}"), value);
        }
        let what = format!("{} {path}", self.method);
        for (n, (name, value)) in query.iter().enumerate() {
            let sep = if n == 0 { '?' } else { '&' };
            path = format!("{path}{sep}{}={}", encode(name), encode(value));
        }
        (path, what)
    }

    /// The path for one meetup, and how errors name the call.
    fn for_meetup(&self, meetup_id: &str) -> (String, String) {
        self.at(&[("meetup_id", meetup_id)], &[])
    }
}

/// A connection to PyBall's plugin API, authenticated with the plugin's token.
pub struct Api {
    /// The API base URL, without a trailing slash.
    base: String,
    /// The plugin's API token, sent as a bearer token.
    token: String,
    /// For plain calls, with a global timeout.
    http: Agent,
    /// Without a global timeout: the event stream stays open for as long as PyBall runs.
    stream: Agent,
}

impl Api {
    /// A client for the API at `base_url`, authenticated with `token`.
    pub fn new(base_url: &str, token: &str) -> Self {
        let config = || {
            Agent::config_builder()
                .max_redirects(0)
                .max_redirects_will_error(false) // hand the 3xx back so check() reports it
                .http_status_as_error(false) // check() turns 4xx/5xx into errors itself
                .timeout_connect(Some(Duration::from_secs(10)))
        };
        Self {
            base: base_url.trim_end_matches('/').to_string(),
            token: token.to_string(),
            // team generation can be slowish
            http: config()
                .timeout_global(Some(Duration::from_secs(60)))
                .build()
                .into(),
            stream: config().build().into(),
        }
    }

    /// Call a bodyless `endpoint` for `meetup_id` and decode its answer.
    pub fn call<Out: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<(), Out>,
        meetup_id: &str,
    ) -> Result<Out> {
        json_body(self.send(endpoint, meetup_id, None)?)
    }

    /// Call `endpoint` for `meetup_id` with `body` as JSON and decode its answer.
    pub fn call_with<In: Serialize, Out: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<In, Out>,
        meetup_id: &str,
        body: &In,
    ) -> Result<Out> {
        let json = Some(serde_json::to_vec(body)?);
        json_body(self.send(endpoint, meetup_id, json)?)
    }

    /// Call a bodyless `endpoint`, `None` when PyBall answers 404.
    pub fn call_optional<Out: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<(), Out>,
        meetup_id: &str,
    ) -> Result<Option<Out>> {
        let resp = self.request(endpoint, meetup_id, None)?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let resp = check(resp, &endpoint.for_meetup(meetup_id).1)?;
        Ok(Some(json_body(resp)?))
    }

    /// Call a bodyless `endpoint` whose path has the `{name}` placeholders of `vars` and
    /// which takes the `query` parameters, and decode its answer.
    pub fn call_params<Out: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<(), Out>,
        vars: &[(&str, &str)],
        query: &[(&str, &str)],
    ) -> Result<Out> {
        json_body(self.send_at(endpoint, vars, query)?)
    }

    /// Call a bodyless `endpoint` with the `query` parameters and return the bytes it
    /// answers with, such as an image.
    pub fn call_bytes(
        &self,
        endpoint: &Endpoint<(), Vec<u8>>,
        query: &[(&str, &str)],
    ) -> Result<Vec<u8>> {
        let mut resp = self.send_at(endpoint, &[], query)?;
        Ok(resp.body_mut().read_to_vec()?)
    }

    /// Call `endpoint` as `call_params` does; fail on any error status.
    fn send_at<In, Out>(
        &self,
        endpoint: &Endpoint<In, Out>,
        vars: &[(&str, &str)],
        query: &[(&str, &str)],
    ) -> Result<Response<Body>> {
        let (path, what) = endpoint.at(vars, query);
        check(self.request_at(endpoint, &path, None)?, &what)
    }

    /// Open the event stream `endpoint` after `last_event_id` (only new events if `None`).
    pub fn events<Out: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<(), Out>,
        last_event_id: Option<u64>,
    ) -> Result<EventStream<Out>> {
        let (path, what) = endpoint.for_meetup("");
        let mut req = self
            .builder(endpoint, &path)
            .header("Accept", "text/event-stream");
        if let Some(id) = last_event_id {
            req = req.header("Last-Event-ID", id.to_string());
        }
        let sent = self.stream.run(req.body(())?);
        let resp = sent.with_context(|| format!("cannot reach PyBall at {}", self.base))?;
        let resp = check(resp, &what)?;
        Ok(EventStream::new(resp.into_body().into_reader()))
    }

    /// Call `endpoint` for `meetup_id` with an optional JSON body; fail on any error status.
    fn send<In, Out>(
        &self,
        endpoint: &Endpoint<In, Out>,
        meetup_id: &str,
        json: Option<Vec<u8>>,
    ) -> Result<Response<Body>> {
        let resp = self.request(endpoint, meetup_id, json)?;
        check(resp, &endpoint.for_meetup(meetup_id).1)
    }

    /// Call `endpoint`, handing back whatever status PyBall answered with.
    fn request<In, Out>(
        &self,
        endpoint: &Endpoint<In, Out>,
        meetup_id: &str,
        json: Option<Vec<u8>>,
    ) -> Result<Response<Body>> {
        let (path, _) = endpoint.for_meetup(meetup_id);
        self.request_at(endpoint, &path, json)
    }

    /// Call `endpoint` on `path`, handing back whatever status PyBall answered with.
    fn request_at<In, Out>(
        &self,
        endpoint: &Endpoint<In, Out>,
        path: &str,
        json: Option<Vec<u8>>,
    ) -> Result<Response<Body>> {
        let req = self.builder(endpoint, path);
        let sent = match (json, endpoint.method) {
            (Some(body), _) => self
                .http
                .run(req.header("Content-Type", "application/json").body(body)?),
            (None, "GET") => self.http.run(req.body(())?),
            (None, _) => self.http.run(req.body(Vec::new())?), // Content-Length: 0, not chunked
        };
        sent.with_context(|| format!("cannot reach PyBall at {}", self.base))
    }

    /// A request for `endpoint` on `path`, with the base URL and the token set.
    fn builder<In, Out>(&self, endpoint: &Endpoint<In, Out>, path: &str) -> request::Builder {
        Request::builder()
            .method(endpoint.method)
            .uri(format!("{}{path}", self.base))
            .header("Authorization", format!("Bearer {}", self.token))
    }
}

/// Reads server-sent events one at a time, each decoded as its endpoint's `Out`.
pub struct EventStream<Out> {
    /// The stream's lines, read as they arrive.
    lines: std::io::Lines<BufReader<Box<dyn Read + Send + Sync + 'static>>>,
    /// Ties the stream to the type its events decode into.
    out: PhantomData<fn() -> Out>,
}

/// What the stream gave: an event, or a keepalive comment (sent every 15 s when idle).
pub enum Frame<Out> {
    /// An event, decoded.
    Event(Box<Out>),
    /// A keepalive comment.
    Keepalive,
}

impl<Out: DeserializeOwned> EventStream<Out> {
    /// A stream reading server-sent events from `reader`.
    fn new(reader: impl Read + Send + Sync + 'static) -> Self {
        let boxed: Box<dyn Read + Send + Sync> = Box::new(reader);
        Self {
            lines: BufReader::new(boxed).lines(),
            out: PhantomData,
        }
    }

    /// The next frame, or `None` when PyBall closes the stream.
    pub fn next_frame(&mut self) -> Result<Option<Frame<Out>>> {
        let mut data = String::new();
        for line in self.lines.by_ref() {
            let line = line.context("reading the event stream")?;
            if line.is_empty() {
                if data.is_empty() {
                    continue;
                }
                let event: Out = serde_json::from_str(&data).context("decoding an event")?;
                return Ok(Some(Frame::Event(Box::new(event))));
            }
            if line.starts_with(':') {
                return Ok(Some(Frame::Keepalive));
            }
            if let Some(chunk) = line.strip_prefix("data:") {
                data.push_str(chunk.strip_prefix(' ').unwrap_or(chunk));
            }
        }
        Ok(None)
    }
}

/// `text` percent-encoded for a query string.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Decode the JSON body of `resp`.
fn json_body<Out: DeserializeOwned>(mut resp: Response<Body>) -> Result<Out> {
    Ok(resp.body_mut().read_json()?)
}

/// `resp` if its status is a success, otherwise an error naming the call (`what`), the
/// status and PyBall's error `code` and `params`.
fn check(mut resp: Response<Body>, what: &str) -> Result<Response<Body>> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let detail = resp
        .body_mut()
        .read_json::<Value>()
        .ok()
        .map(|v| format!("{} {}", v["code"].as_str().unwrap_or_default(), v["params"]))
        .unwrap_or_default();
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            bail!("{what}: {status} {detail} — check PYBALL_API_TOKEN and the plugin's scopes")
        }
        _ => bail!("{what}: {status} {detail}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Event {
        id: u64,
        #[serde(rename = "type")]
        kind: String,
    }

    #[test]
    fn fills_the_path_and_encodes_the_query() {
        let endpoint: Endpoint<(), ()> =
            Endpoint::new("PUT", "/meetups/{meetup_id}/players/{player_id}");
        let (path, what) = endpoint.at(
            &[("meetup_id", "m1"), ("player_id", "p2")],
            &[("date", "2026-11-25T20:00"), ("a b", "ñ")],
        );
        assert_eq!(
            path,
            "/meetups/m1/players/p2?date=2026-11-25T20%3A00&a%20b=%C3%B1"
        );
        assert_eq!(what, "PUT /meetups/m1/players/p2");
    }

    #[test]
    fn reads_events_and_keepalives() {
        let raw = "id: 7\nevent: substitute_search.closed\n\
                   data: {\"id\":7,\"type\":\"substitute_search.closed\"}\n\n: ping\n\n";
        let mut stream = EventStream::<Event>::new(std::io::Cursor::new(raw.as_bytes()));
        let Some(Frame::Event(event)) = stream.next_frame().unwrap() else {
            panic!("expected an event");
        };
        assert_eq!(event.id, 7);
        assert_eq!(event.kind, "substitute_search.closed");
        assert!(matches!(
            stream.next_frame().unwrap(),
            Some(Frame::Keepalive)
        ));
        assert!(stream.next_frame().unwrap().is_none());
    }
}
