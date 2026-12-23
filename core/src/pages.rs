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

//! The page tokens: `match_token` opens `/match` and the two match API routes,
//! `manage_token` everything. A token arrives once as `?token=`, which sets its cookie and
//! redirects to the clean URL; the cookie carries it from then on. Static assets, the
//! plugin API (which checks bearers itself) and the signup page (which checks its own link
//! and claims, [`crate::signup`]) are never gated, and with both tokens empty nothing is.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Redirect, Response};

use crate::api::{ApiError, same};
use crate::messages::Messages;

/// The paths open without a token.
const PUBLIC_PATHS: [&str; 7] = [
    "/",
    "/signup",
    "/api/signup",
    "/favicon.ico",
    "/sw.js",
    "/manifest-match.json",
    "/manifest-manage.json",
];
/// The path prefixes open without a page token.
const PUBLIC_PREFIXES: [&str; 6] = [
    "/css/",
    "/icons/",
    "/js/",
    "/lang/",
    "/api/v1/",
    "/api/signup/",
];
/// The page API routes the match token opens; a `{...}` segment matches any segment.
const MATCH_API_ROUTES: [(Method, &str); 3] = [
    (Method::GET, "/api/settings"),
    (Method::GET, "/api/matches/active"),
    (Method::POST, "/api/matches/{date}/result"),
];

/// The two page tokens, and whether their cookies are `Secure`; an empty token opens nothing.
#[derive(Debug, Clone)]
pub struct PageTokens {
    /// The token opening `/match`.
    pub match_token: String,
    /// The token opening `/match` and `/manage`.
    pub manage_token: String,
    /// Whether the cookies carry `Secure`: the club is served over `https://`.
    pub secure: bool,
    /// The core's messages in the club's language, for the 401 page.
    pub messages: Messages,
}

/// What a page token opens.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scope {
    /// `/match` and its API routes.
    Match,
    /// Everything.
    Manage,
}

/// The middleware: let a request through, or answer it with a redirect or a refusal.
pub async fn check(State(tokens): State<PageTokens>, request: Request, next: Next) -> Response {
    if tokens.match_token.is_empty() && tokens.manage_token.is_empty() {
        return next.run(request).await;
    }
    let path = request.uri().path().to_owned();
    if PUBLIC_PATHS.contains(&path.as_str()) || PUBLIC_PREFIXES.iter().any(|p| path.starts_with(p))
    {
        return next.run(request).await;
    }
    let required = required_scope(request.method(), &path);
    let query: Vec<(String, String)> =
        serde_urlencoded::from_str(request.uri().query().unwrap_or("")).unwrap_or_default();
    if let Some((_, token)) = query.iter().find(|(k, _)| k == "token") {
        let Some(scope) = tokens.classify(token) else {
            return refusal(StatusCode::UNAUTHORIZED, "invalid_token");
        };
        if scope != Scope::Manage && scope != required {
            return refusal(StatusCode::FORBIDDEN, "forbidden");
        }
        let rest: Vec<_> = query.iter().filter(|(k, _)| k != "token").collect();
        let clean = if rest.is_empty() {
            path
        } else {
            format!("{path}?{}", serde_urlencoded::to_string(rest).unwrap())
        };
        let mut response = Redirect::to(&clean).into_response();
        *response.status_mut() = StatusCode::FOUND;
        response.headers_mut().insert(
            header::SET_COOKIE,
            set_cookie(cookie_name(scope), token, tokens.secure),
        );
        return response;
    }
    let [manage, matched] = [Scope::Manage, Scope::Match].map(|scope| {
        cookie(request.headers(), cookie_name(scope)).and_then(|t| tokens.classify(t))
    });
    if manage == Some(Scope::Manage) {
        return next.run(request).await;
    }
    if matched == Some(Scope::Match) {
        if required == Scope::Match {
            return next.run(request).await;
        }
        return refusal(StatusCode::FORBIDDEN, "forbidden");
    }
    if path.starts_with("/api/") {
        return refusal(StatusCode::UNAUTHORIZED, "unauthorized");
    }
    let title = tokens.messages.t("unauthorized.title", &[]);
    (StatusCode::UNAUTHORIZED, Html(format!("<h1>{title}</h1>"))).into_response()
}

impl PageTokens {
    /// What `token` opens, if anything.
    fn classify(&self, token: &str) -> Option<Scope> {
        if !self.manage_token.is_empty() && same(token, &self.manage_token) {
            Some(Scope::Manage)
        } else if !self.match_token.is_empty() && same(token, &self.match_token) {
            Some(Scope::Match)
        } else {
            None
        }
    }
}

/// The scope a request for `path` with `method` needs.
fn required_scope(method: &Method, path: &str) -> Scope {
    let match_route = MATCH_API_ROUTES
        .iter()
        .any(|(m, route)| m == method && route_matches(route, path));
    if path == "/match" || match_route {
        Scope::Match
    } else {
        Scope::Manage
    }
}

/// Whether `path` fits `route`, whose `{...}` segments match any one segment.
fn route_matches(route: &str, path: &str) -> bool {
    route.split('/').count() == path.split('/').count()
        && route
            .split('/')
            .zip(path.split('/'))
            .all(|(r, p)| r == p || r.starts_with('{'))
}

/// The cookie holding the token of `scope`.
fn cookie_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Match => "pyball_match_token",
        Scope::Manage => "pyball_manage_token",
    }
}

/// The `Set-Cookie` value keeping `value`, a token, as cookie `name` for a year, sent only
/// over `https://` when `secure`.
pub fn set_cookie(name: &str, value: &str, secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    format!("{name}={value}; HttpOnly; Max-Age=31536000; Path=/; SameSite=lax{secure}")
        .parse()
        .expect("a token is a valid cookie value")
}

/// The value of cookie `name`, if the request sent it.
pub fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.trim_matches('"'))
}

/// A response with `status` and the refusal `code`, as an `ErrorOut`.
fn refusal(status: StatusCode, code: &'static str) -> Response {
    ApiError::new(status, code).into_response()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::middleware::from_fn_with_state;
    use axum::routing::{get, post};
    use tower::ServiceExt;

    use super::*;

    /// Stub pages and API routes behind the middleware, each answering "ok".
    fn app(match_token: &str, manage_token: &str) -> Router {
        secure_app(match_token, manage_token, false)
    }

    /// Like [`app`], its cookies `Secure` or not.
    fn secure_app(match_token: &str, manage_token: &str, secure: bool) -> Router {
        let tokens = PageTokens {
            match_token: match_token.into(),
            manage_token: manage_token.into(),
            secure,
            messages: Messages::load("en", Path::new("")),
        };
        Router::new()
            .route("/match", get(|| async { "ok" }))
            .route("/manage", get(|| async { "ok" }))
            .route("/js/app.js", get(|| async { "ok" }))
            .route("/css/tokens.css", get(|| async { "ok" }))
            .route("/api/settings", get(|| async { "ok" }))
            .route("/api/matches/active", get(|| async { "ok" }))
            .route(
                "/api/matches/{date}/result",
                post(|| async { "ok" }).put(|| async { "ok" }),
            )
            .route("/api/players", get(|| async { "ok" }))
            .route("/api/v1/settings", get(|| async { "ok" }))
            .layer(from_fn_with_state(tokens, check))
    }

    struct Reply {
        status: StatusCode,
        headers: HeaderMap,
        body: String,
    }

    async fn send(app: Router, request: axum::http::request::Builder) -> Reply {
        let response = app
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        Reply {
            status,
            headers,
            body: String::from_utf8(body.to_vec()).unwrap(),
        }
    }

    async fn get_with_cookie(path: &str, cookie: Option<&str>) -> Reply {
        let mut request = Request::get(path);
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        send(app("m", "M"), request).await
    }

    #[tokio::test]
    async fn without_tokens_everything_is_open() {
        let reply = send(app("", ""), Request::get("/manage")).await;
        assert_eq!((reply.status, reply.body.as_str()), (StatusCode::OK, "ok"));
    }

    #[tokio::test]
    async fn a_token_param_sets_its_cookie_and_redirects_to_the_clean_url() {
        let reply = send(app("m", "M"), Request::get("/manage?token=M&tab=players")).await;
        assert_eq!(reply.status, StatusCode::FOUND);
        assert_eq!(reply.headers[header::LOCATION], "/manage?tab=players");
        assert_eq!(
            reply.headers[header::SET_COOKIE],
            "pyball_manage_token=M; HttpOnly; Max-Age=31536000; Path=/; SameSite=lax"
        );
        let reply = send(app("m", "M"), Request::get("/match?token=m")).await;
        assert_eq!(reply.headers[header::LOCATION], "/match");
        assert!(
            reply.headers[header::SET_COOKIE]
                .to_str()
                .unwrap()
                .starts_with("pyball_match_token=m;")
        );
    }

    #[tokio::test]
    async fn cookies_are_secure_only_when_the_club_is_served_over_https() {
        for (secure, scope, token) in [
            (false, "manage", "M"),
            (false, "match", "m"),
            (true, "manage", "M"),
            (true, "match", "m"),
        ] {
            let request = Request::get(format!("/{scope}?token={token}"));
            let reply = send(secure_app("m", "M", secure), request).await;
            let cookie = reply.headers[header::SET_COOKIE]
                .to_str()
                .unwrap()
                .to_owned();
            assert!(
                cookie.starts_with(&format!("pyball_{scope}_token=")),
                "{cookie}"
            );
            assert_eq!(cookie.ends_with("; Secure"), secure, "{cookie}");
        }
    }

    #[tokio::test]
    async fn a_bad_or_too_weak_token_param_is_refused() {
        let reply = send(app("m", "M"), Request::get("/manage?token=nope")).await;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (
                StatusCode::UNAUTHORIZED,
                r#"{"code":"invalid_token","params":{}}"#
            )
        );
        let reply = send(app("m", "M"), Request::get("/manage?token=m")).await;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (StatusCode::FORBIDDEN, r#"{"code":"forbidden","params":{}}"#)
        );
    }

    #[tokio::test]
    async fn the_manage_cookie_opens_everything_and_the_match_cookie_only_the_match() {
        for path in ["/manage", "/match", "/api/players"] {
            let reply = get_with_cookie(path, Some("a=b; pyball_manage_token=M")).await;
            assert_eq!(reply.status, StatusCode::OK, "{path}");
        }
        let matched = Some("pyball_match_token=m");
        assert_eq!(
            get_with_cookie("/match", matched).await.status,
            StatusCode::OK
        );
        for path in ["/api/settings", "/api/matches/active"] {
            assert_eq!(
                get_with_cookie(path, matched).await.status,
                StatusCode::OK,
                "{path}"
            );
        }
        let result = "/api/matches/2026-12-02T20:00/result";
        let finish = Request::post(result).header(header::COOKIE, "pyball_match_token=m");
        assert_eq!(send(app("m", "M"), finish).await.status, StatusCode::OK);
        let correct = Request::put(result).header(header::COOKIE, "pyball_match_token=m");
        assert_eq!(
            send(app("m", "M"), correct).await.status,
            StatusCode::FORBIDDEN,
            "correcting a result needs the manage token"
        );
        let reply = get_with_cookie("/manage", matched).await;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (StatusCode::FORBIDDEN, r#"{"code":"forbidden","params":{}}"#)
        );
    }

    #[tokio::test]
    async fn the_401_page_is_in_the_clubs_language() {
        let tokens = PageTokens {
            manage_token: "M".into(),
            messages: Messages::load("es", Path::new("")),
            match_token: String::new(),
            secure: false,
        };
        let app = Router::new()
            .route("/manage", get(|| async { "ok" }))
            .layer(from_fn_with_state(tokens, check));
        let page = send(app, Request::get("/manage")).await;
        assert_eq!(page.body, "<h1>Acceso no autorizado</h1>");
    }

    #[tokio::test]
    async fn no_credentials_is_a_401_page_or_json_by_path() {
        let page = get_with_cookie("/manage", None).await;
        assert_eq!(
            (page.status, page.body.as_str()),
            (StatusCode::UNAUTHORIZED, "<h1>Unauthorized access</h1>")
        );
        let api = get_with_cookie("/api/players", Some("pyball_manage_token=wrong")).await;
        assert_eq!(
            (api.status, api.body.as_str()),
            (
                StatusCode::UNAUTHORIZED,
                r#"{"code":"unauthorized","params":{}}"#
            )
        );
    }

    #[tokio::test]
    async fn static_assets_and_the_plugin_api_are_not_gated() {
        for path in ["/js/app.js", "/css/tokens.css", "/api/v1/settings"] {
            assert_eq!(
                get_with_cookie(path, None).await.status,
                StatusCode::OK,
                "{path}"
            );
        }
    }
}
