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

//! The plugin API, `/api/v1`: its bearer tokens and scopes, its errors, and the routes
//! that need no meetup.

use std::collections::BTreeSet;
use std::convert::Infallible;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use axum::Json;
use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde_json::{Map, Value, json};

use crate::config::{Config, PLUGIN_SCOPES, Plugin};
use crate::data::{DataDir, DataError, Player};
use crate::events::EventLog;
use crate::plugins::Supervisor;
use crate::server::Reload;

/// The committed contract, `plugins/openapi.json`.
pub const OPENAPI: &str = include_str!("../../plugins/openapi.json");

/// `/api/v1/openapi.json`: the committed contract with the API's base path as its server.
static SERVED_OPENAPI: LazyLock<String> = LazyLock::new(|| {
    let mut schema: Value = serde_json::from_str(OPENAPI).expect("plugins/openapi.json is JSON");
    schema["servers"] = json!([{ "url": "/api/v1" }]);
    schema.to_string()
});

/// What every `/api/v1` handler shares.
#[derive(Clone)]
pub struct ApiState {
    /// The loaded `config.toml`.
    pub config: Arc<Config>,
    /// The tokens the API accepts.
    pub credentials: Arc<Credentials>,
    /// The event log, for writing events and streaming them.
    pub events: EventLog,
    /// The plugins, which an import stops while it replaces `data/`.
    pub plugins: Arc<tokio::sync::Mutex<Supervisor>>,
    /// Makes the server reread `config.toml`.
    pub reload: Reload,
    /// The data folder.
    pub data: DataDir,
}

/// The bearer tokens `/api/v1` accepts: the manage token, which grants every scope, and
/// one per declared plugin with its own scopes, generated at each start and never stored.
#[derive(Debug, Default)]
pub struct Credentials {
    /// The manage token, granting every scope.
    manage_token: String,
    /// A token per declared plugin.
    plugins: Vec<PluginToken>,
}

/// A declared plugin's token and what it may do.
#[derive(Debug)]
struct PluginToken {
    /// The plugin's name.
    name: String,
    /// The token, random at each start.
    token: String,
    /// The scopes the plugin declares.
    scopes: BTreeSet<String>,
}

/// A refusal, answered as `{"code": ..., "params": {...}}`: an `ErrorOut`. The code names
/// what was refused and the params carry its values; each client words it in its language.
#[derive(Debug)]
pub struct ApiError {
    /// The status to answer with.
    status: StatusCode,
    /// The code of what was refused.
    pub(crate) code: &'static str,
    /// The values the client words the refusal with.
    pub(crate) params: Value,
}

/// The `/api/v1` routes, to nest under that prefix.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/settings", get(settings))
        .route("/players", get(players))
        .route("/openapi.json", get(openapi))
        .route("/events", get(events))
        .merge(crate::meetups::routes())
        .merge(crate::teams::routes())
        .merge(crate::matches::routes())
        .merge(crate::stats::routes())
        .fallback(not_found)
        .with_state(state)
}

impl Credentials {
    /// Accept `manage_token` (none when empty) and a new random token for each of `plugins`.
    pub fn new(manage_token: &str, plugins: &[Plugin]) -> Self {
        let plugins = plugins
            .iter()
            .map(|plugin| PluginToken {
                name: plugin.name.clone(),
                token: random_token(),
                scopes: plugin.scopes.clone(),
            })
            .collect();
        Self {
            manage_token: manage_token.to_owned(),
            plugins,
        }
    }

    /// The token handed to the plugin `name` as `PYBALL_API_TOKEN`.
    pub fn token_for(&self, name: &str) -> Option<&str> {
        self.plugins
            .iter()
            .find(|plugin| plugin.name == name)
            .map(|plugin| plugin.token.as_str())
    }

    /// The scopes `token` grants, or `None` if it is no valid token.
    pub fn scopes_for(&self, token: &str) -> Option<BTreeSet<String>> {
        if !self.manage_token.is_empty() && same(token, &self.manage_token) {
            return Some(PLUGIN_SCOPES.iter().map(|s| s.to_string()).collect());
        }
        self.plugins
            .iter()
            .find(|plugin| same(token, &plugin.token))
            .map(|plugin| plugin.scopes.clone())
    }

    /// Let through a request whose bearer holds `scope`, or any valid bearer for `None`.
    pub fn require(&self, headers: &HeaderMap, scope: Option<&str>) -> Result<(), ApiError> {
        let scopes = bearer(headers).and_then(|token| self.scopes_for(token));
        let Some(scopes) = scopes else {
            return Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized"));
        };
        match scope {
            Some(scope) if !scopes.contains(scope) => {
                Err(ApiError::new(StatusCode::FORBIDDEN, "missing_scope")
                    .with(json!({ "scope": scope })))
            }
            _ => Ok(()),
        }
    }
}

impl ApiError {
    /// A refusal with `status` and `code`, and no params.
    pub fn new(status: StatusCode, code: &'static str) -> Self {
        Self {
            status,
            code,
            params: json!({}),
        }
    }

    /// This refusal with the values `params`, an object.
    pub fn with(mut self, params: Value) -> Self {
        self.params = params;
        self
    }

    /// A 422 for parameter `name` in `location` (`query`, `header`) that is `kind` of wrong.
    pub fn invalid_query(location: &str, name: &str, kind: &str) -> Self {
        Self::invalid(json!([location, name]), kind)
    }

    /// A 422 for what `loc` locates, such as `["body", "name"]`, that is `kind` of wrong.
    pub fn invalid(loc: Value, kind: &str) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_field")
            .with(json!({ "loc": loc, "type": kind }))
    }
}

impl From<DataError> for ApiError {
    /// A `data/` file the core cannot read or write: logged, and a 500.
    fn from(error: DataError) -> Self {
        tracing::error!("{error}");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(json!({ "code": self.code, "params": self.params }));
        if self.status == StatusCode::UNAUTHORIZED {
            return (self.status, [(header::WWW_AUTHENTICATE, "Bearer")], body).into_response();
        }
        (self.status, body).into_response()
    }
}

/// The JSON object a body holds, or the 422 for one that holds none.
pub fn json_object(body: &[u8]) -> Result<Map<String, Value>, ApiError> {
    if body.is_empty() {
        return Err(ApiError::invalid(json!(["body"]), "missing"));
    }
    match serde_json::from_slice(body) {
        Ok(Value::Object(fields)) => Ok(fields),
        Ok(_) => Err(ApiError::invalid(json!(["body"]), "model_attributes_type")),
        Err(_) => Err(ApiError::invalid(json!(["body"]), "json_invalid")),
    }
}

/// The 422 for a body without field `name`.
pub fn missing(name: &str) -> ApiError {
    ApiError::invalid(json!(["body", name]), "missing")
}

/// The club settings: `display_date_format` and `locale`, which dates are displayed with,
/// and the `location` and `default_hour` of a new meetup.
pub fn display_settings(config: &Config) -> Value {
    json!({
        "display_date_format": config.display_date_format,
        "locale": config.locale,
        "location": config.location,
        "default_hour": config.default_hour,
    })
}

/// Return the club settings a plugin displays with.
async fn settings(State(state): State<ApiState>, headers: HeaderMap) -> Result<Response, ApiError> {
    state.credentials.require(&headers, None)?;
    Ok(Json(display_settings(&state.config)).into_response())
}

/// List every player.
async fn players(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Player>>, ApiError> {
    state.credentials.require(&headers, Some("players:read"))?;
    Ok(Json(state.data.players()?))
}

/// Stream events as server-sent events, each with its id, type and JSON data.
///
/// Resume with the Last-Event-ID header or ?after=<id> to receive every later event in
/// order, then the live ones; ?after=0 replays the whole log. With neither, only new events
/// are sent: every event written after the 200 arrives. An idle stream sends a `: ping`
/// comment every 15 s.
async fn events(
    State(state): State<ApiState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Result<Response, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let query: Vec<(String, String)> =
        serde_urlencoded::from_str(query.as_deref().unwrap_or("")).unwrap_or_default();
    let after = query
        .iter()
        .rev()
        .find(|(k, _)| k == "after")
        .map(|(_, v)| v.as_str());
    let after = position("query", "after", after)?;
    let header = headers
        .get("last-event-id")
        .map(|v| v.to_str().unwrap_or("\u{fffd}"));
    let last_event_id = position("header", "last-event-id", header)?;
    // Subscribed before the 200 is sent, so no event written after it is missed.
    let subscription = state.events.subscribe(last_event_id.or(after));
    let stream = futures_util::stream::unfold(subscription, |mut subscription| async move {
        let event = subscription.next().await?;
        let sse = Event::default()
            .id(event["id"].to_string())
            .event(event["type"].as_str().unwrap_or_default())
            .data(event.to_string());
        Some((Ok::<_, Infallible>(sse), subscription))
    });
    let keep_alive = KeepAlive::new()
        .interval(Duration::from_secs(15))
        .text("ping");
    Ok(Sse::new(stream).keep_alive(keep_alive).into_response())
}

/// An event id from `value`: an integer of at least 0.
fn position(location: &str, name: &str, value: Option<&str>) -> Result<Option<u64>, ApiError> {
    let Some(value) = value else { return Ok(None) };
    match value.trim().parse::<i64>() {
        Ok(id) if id >= 0 => Ok(Some(id as u64)),
        Ok(_) => Err(ApiError::invalid_query(
            location,
            name,
            "greater_than_equal",
        )),
        Err(_) => Err(ApiError::invalid_query(location, name, "int_parsing")),
    }
}

/// The plugin API's schema, served at `/api/v1/openapi.json`.
async fn openapi() -> Response {
    let body = SERVED_OPENAPI.as_str();
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// The answer to a path no route matches.
async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not_found")
}

/// The token of an `Authorization: Bearer <token>` header, if any.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}

/// A new random token.
pub fn random_token() -> String {
    rand::random::<[u8; 32]>()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Compare two tokens in time that depends only on their lengths.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;
    use crate::config::tests::sample_config;

    /// Credentials for the manage token `manage` and a plugin `reader` that reads players.
    fn credentials() -> Credentials {
        let reader = Plugin {
            name: "reader".into(),
            command: vec!["true".into()],
            scopes: ["players:read".into()].into(),
            enabled: true,
        };
        Credentials::new("manage", &[reader])
    }

    fn app(credentials: Credentials) -> axum::Router {
        let events =
            EventLog::open(&std::env::temp_dir().join("pyball-api-tests/none.jsonl")).unwrap();
        app_with(credentials, events)
    }

    fn app_with(credentials: Credentials, events: EventLog) -> axum::Router {
        let state = ApiState {
            config: Arc::new(sample_config()),
            credentials: Arc::new(credentials),
            events,
            plugins: Arc::new(tokio::sync::Mutex::new(Supervisor::start(
                &[],
                Arc::default(),
                "",
                std::path::PathBuf::new(),
            ))),
            reload: crate::server::reload_channel().0,
            data: DataDir::new(std::env::temp_dir().join("pyball-api-tests/none"), 10),
        };
        axum::Router::new().nest("/api/v1", router(state))
    }

    async fn get(path: &str, token: Option<&str>) -> (StatusCode, HeaderMap, Value) {
        get_from(app(credentials()), path, token).await
    }

    async fn get_from(
        app: axum::Router,
        path: &str,
        token: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut request = Request::get(path);
        if let Some(token) = token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        let response = app
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            headers,
            serde_json::from_slice(&body).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn settings_answer_any_valid_token() {
        let credentials = credentials();
        let reader = credentials.token_for("reader").unwrap().to_owned();
        let app = app(credentials);
        for token in ["manage", reader.as_str()] {
            let (status, _, body) = get_from(app.clone(), "/api/v1/settings", Some(token)).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                body,
                json!({
                    "display_date_format": "%Y-%m-%d %H:%M",
                    "locale": "C.UTF-8",
                    "location": "Campo",
                    "default_hour": "20:00",
                })
            );
        }
    }

    #[tokio::test]
    async fn a_missing_or_wrong_token_is_a_401_with_a_bearer_challenge() {
        for token in [None, Some("wrong"), Some("")] {
            let (status, headers, body) = get("/api/v1/settings", token).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{token:?}");
            assert_eq!(headers[header::WWW_AUTHENTICATE], "Bearer");
            assert_eq!(body, json!({ "code": "unauthorized", "params": {} }));
        }
    }

    #[test]
    fn each_plugin_gets_its_own_random_token_with_its_scopes() {
        let (first, second) = (credentials(), credentials());
        let token = first.token_for("reader").unwrap();
        assert_eq!(token.len(), 64);
        assert_ne!(token, second.token_for("reader").unwrap());
        assert_eq!(
            first.scopes_for(token),
            Some(["players:read".into()].into())
        );
        assert_eq!(first.token_for("writer"), None);
        assert_eq!(first.scopes_for("reader"), None);
    }

    #[test]
    fn a_token_without_the_scope_is_a_403() {
        let credentials = credentials();
        let mut headers = HeaderMap::new();
        let reader = format!("Bearer {}", credentials.token_for("reader").unwrap());
        headers.insert(header::AUTHORIZATION, reader.parse().unwrap());
        assert!(credentials.require(&headers, Some("players:read")).is_ok());
        let refused = credentials
            .require(&headers, Some("meetups:write"))
            .unwrap_err();
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
        assert_eq!(refused.code, "missing_scope");
        assert_eq!(refused.params, json!({ "scope": "meetups:write" }));
        headers.insert(header::AUTHORIZATION, "Bearer manage".parse().unwrap());
        assert!(credentials.require(&headers, Some("meetups:write")).is_ok());
    }

    #[test]
    fn no_manage_token_means_no_manage_access() {
        let credentials = Credentials::new("", &[]);
        assert_eq!(credentials.scopes_for(""), None);
    }

    #[tokio::test]
    async fn the_committed_openapi_json_is_served_without_a_token() {
        let (status, headers, body) = get("/api/v1/openapi.json", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "application/json");
        let mut committed: Value = serde_json::from_str(OPENAPI).unwrap();
        committed["servers"] = json!([{ "url": "/api/v1" }]);
        assert_eq!(body, committed);
    }

    #[tokio::test]
    async fn an_unknown_path_is_a_json_404() {
        let (status, _, body) = get("/api/v1/nothing", Some("manage")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "code": "not_found", "params": {} }));
    }

    #[tokio::test]
    async fn the_stream_needs_meetups_read_before_it_checks_its_position() {
        let (status, _, _) = get("/api/v1/events?after=-1", None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let credentials = credentials();
        let reader = credentials.token_for("reader").unwrap().to_owned();
        let (status, _, body) = get_from(app(credentials), "/api/v1/events", Some(&reader)).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(
            body,
            json!({ "code": "missing_scope", "params": { "scope": "meetups:read" } })
        );
    }

    #[tokio::test]
    async fn a_negative_or_wordy_position_is_a_validation_error() {
        for (query, kind) in [
            ("after=-1", "greater_than_equal"),
            ("after=x", "int_parsing"),
        ] {
            let (status, _, body) = get(&format!("/api/v1/events?{query}"), Some("manage")).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{query}");
            assert_eq!(body["code"], "invalid_field");
            assert_eq!(
                body["params"],
                json!({ "loc": ["query", "after"], "type": kind })
            );
        }
    }

    #[tokio::test]
    async fn the_stream_replays_after_a_position_then_follows() {
        let dir = tempfile::tempdir().unwrap();
        let log = EventLog::open(&dir.path().join("events.jsonl")).unwrap();
        log.append("meetup.created", json!({}), Default::default())
            .unwrap();
        log.append("player.joined", json!({}), Default::default())
            .unwrap();
        let request = Request::get("/api/v1/events")
            .header("Authorization", "Bearer manage")
            .header("Last-Event-ID", "1")
            .body(Body::empty())
            .unwrap();
        let response = app_with(credentials(), log.clone())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "text/event-stream"
        );
        log.append("player.left", json!({}), Default::default())
            .unwrap();
        log.close();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        let frames: Vec<&str> = text.split("\n\n").filter(|f| !f.is_empty()).collect();
        assert_eq!(frames.len(), 2, "{text}");
        assert!(
            frames[0].starts_with("id: 2\nevent: player.joined\ndata: {"),
            "{text}"
        );
        assert!(
            frames[1].starts_with("id: 3\nevent: player.left\ndata: {"),
            "{text}"
        );
    }
}
