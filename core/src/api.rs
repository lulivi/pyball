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
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde_json::{Value, json};

use crate::config::{Config, PLUGIN_SCOPES};

/// The committed contract, served as `/api/v1/openapi.json`.
pub const OPENAPI: &str = include_str!("../../plugins/openapi.json");

/// What every `/api/v1` handler shares.
#[derive(Clone)]
pub struct ApiState {
    pub config: Arc<Config>,
    pub credentials: Arc<Credentials>,
}

/// The bearer tokens `/api/v1` accepts: the manage token, which grants every scope, and
/// one per plugin with its own scopes.
#[derive(Debug, Default)]
pub struct Credentials {
    manage_token: String,
    plugins: Vec<(String, BTreeSet<String>)>,
}

/// A refusal, answered as `{"detail": ...}`: an `ErrorOut`, or FastAPI's validation list.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    detail: Value,
}

/// The `/api/v1` routes, to nest under that prefix.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/settings", get(settings))
        .route("/openapi.json", get(openapi))
        .fallback(not_found)
        .with_state(state)
}

impl Credentials {
    /// Accept `manage_token` (none when empty) and each plugin's `(token, scopes)`.
    pub fn new(manage_token: &str, plugins: Vec<(String, BTreeSet<String>)>) -> Self {
        Self {
            manage_token: manage_token.to_owned(),
            plugins,
        }
    }

    /// The scopes `token` grants, or `None` if it is no valid token.
    pub fn scopes_for(&self, token: &str) -> Option<BTreeSet<String>> {
        if !self.manage_token.is_empty() && same(token, &self.manage_token) {
            return Some(PLUGIN_SCOPES.iter().map(|s| s.to_string()).collect());
        }
        self.plugins
            .iter()
            .find(|(known, _)| same(token, known))
            .map(|(_, scopes)| scopes.clone())
    }

    /// Let through a request whose bearer holds `scope`, or any valid bearer for `None`.
    pub fn require(&self, headers: &HeaderMap, scope: Option<&str>) -> Result<(), ApiError> {
        let scopes = bearer(headers).and_then(|token| self.scopes_for(token));
        let Some(scopes) = scopes else {
            return Err(ApiError::new(StatusCode::UNAUTHORIZED, "Unauthorized"));
        };
        match scope {
            Some(scope) if !scopes.contains(scope) => Err(ApiError::new(
                StatusCode::FORBIDDEN,
                &format!("Missing scope {scope}"),
            )),
            _ => Ok(()),
        }
    }
}

impl ApiError {
    pub fn new(status: StatusCode, detail: &str) -> Self {
        Self {
            status,
            detail: detail.into(),
        }
    }

    /// A 422 for query parameter `name`, shaped like FastAPI's `HTTPValidationError`.
    pub fn invalid_query(location: &str, name: &str, message: &str, kind: &str) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            detail: json!([{ "loc": [location, name], "msg": message, "type": kind }]),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(json!({ "detail": self.detail }));
        if self.status == StatusCode::UNAUTHORIZED {
            return (self.status, [(header::WWW_AUTHENTICATE, "Bearer")], body).into_response();
        }
        (self.status, body).into_response()
    }
}

/// Return the club settings a plugin displays with.
async fn settings(State(state): State<ApiState>, headers: HeaderMap) -> Result<Response, ApiError> {
    state.credentials.require(&headers, None)?;
    let config = &state.config;
    Ok(Json(json!({
        "display_date_format": config.display_date_format,
        "locale": config.locale,
    }))
    .into_response())
}

async fn openapi() -> Response {
    ([(header::CONTENT_TYPE, "application/json")], OPENAPI).into_response()
}

async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "Not Found")
}

/// The token of an `Authorization: Bearer <token>` header, if any.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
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

    fn app() -> axum::Router {
        let reader = ("reader".to_owned(), ["players:read".to_owned()].into());
        let state = ApiState {
            config: Arc::new(sample_config()),
            credentials: Arc::new(Credentials::new("manage", vec![reader])),
        };
        axum::Router::new().nest("/api/v1", router(state))
    }

    async fn get(path: &str, token: Option<&str>) -> (StatusCode, HeaderMap, Value) {
        let mut request = Request::get(path);
        if let Some(token) = token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        let response = app()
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
        for token in ["manage", "reader"] {
            let (status, _, body) = get("/api/v1/settings", Some(token)).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                body,
                json!({ "display_date_format": "%Y-%m-%d %H:%M", "locale": "C.UTF-8" })
            );
        }
    }

    #[tokio::test]
    async fn a_missing_or_wrong_token_is_a_401_with_a_bearer_challenge() {
        for token in [None, Some("wrong"), Some("")] {
            let (status, headers, body) = get("/api/v1/settings", token).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{token:?}");
            assert_eq!(headers[header::WWW_AUTHENTICATE], "Bearer");
            assert_eq!(body, json!({ "detail": "Unauthorized" }));
        }
    }

    #[test]
    fn a_token_without_the_scope_is_a_403() {
        let credentials = Credentials::new(
            "manage",
            vec![("reader".into(), ["players:read".into()].into())],
        );
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, "Bearer reader".parse().unwrap());
        assert!(credentials.require(&headers, Some("players:read")).is_ok());
        let refused = credentials
            .require(&headers, Some("meetups:write"))
            .unwrap_err();
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
        assert_eq!(refused.detail, "Missing scope meetups:write");
        headers.insert(header::AUTHORIZATION, "Bearer manage".parse().unwrap());
        assert!(credentials.require(&headers, Some("meetups:write")).is_ok());
    }

    #[test]
    fn no_manage_token_means_no_manage_access() {
        let credentials = Credentials::new("", vec![]);
        assert_eq!(credentials.scopes_for(""), None);
    }

    #[tokio::test]
    async fn the_committed_openapi_json_is_served_without_a_token() {
        let (status, headers, body) = get("/api/v1/openapi.json", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "application/json");
        assert_eq!(body, serde_json::from_str::<Value>(OPENAPI).unwrap());
    }

    #[tokio::test]
    async fn an_unknown_path_is_a_json_404() {
        let (status, _, body) = get("/api/v1/nothing", Some("manage")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "detail": "Not Found" }));
    }
}
