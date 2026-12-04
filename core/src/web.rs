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

//! The web pages, built into the binary from `web/`: `/` answers a health check, `/match`
//! and `/manage` their pages, and every other file of `web/` is served at its path.
//! `/sw.js` names its cache after the version, the manifests carry the club's name and
//! theme colour, `/api/settings` the club's date settings and the languages of the pages, and a configured `icons_dir`
//! serves `/icons/` in place of the bundled icons.

use std::path::{Component, Path, PathBuf};

use axum::Json;
use axum::Router;
use axum::extract::{self, State};
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use rust_embed::RustEmbed;
use serde_json::{Value, json};

use crate::VERSION;
use crate::api::{ApiError, display_settings};
use crate::config::Config;

/// The files of `web/`, embedded in the binary, without its test tooling or the page
/// API's schema.
#[derive(RustEmbed)]
#[folder = "../web/"]
#[exclude = "node_modules/*"]
#[exclude = "tests/*"]
#[exclude = "package*.json"]
#[exclude = "vitest.config.js"]
#[exclude = "openapi.json"]
struct Web;

/// The page routes, with every other path answered from `web/`.
pub fn router(config: &Config) -> Router {
    let manifests = ["match", "manage"].map(|page| {
        let label = config.messages.t(&format!("manifest.{page}"), &[]);
        manifest(&config.name, &config.theme_color, page, &label)
    });
    let [match_manifest, manage_manifest] = manifests.map(|m| get(move || async { Json(m) }));
    let router = Router::new()
        .route("/", get(|| async { Json(json!({ "status": "ok" })) }))
        .route("/match", get(|| async { embedded("match.html") }))
        .route("/manage", get(|| async { embedded("manage.html") }))
        .route("/sw.js", get(service_worker))
        .route("/manifest-match.json", match_manifest)
        .route("/manifest-manage.json", manage_manifest)
        .route("/api/settings", get(Json(page_settings(config))))
        .fallback(|uri: Uri| async move { embedded(uri.path().trim_start_matches('/')) });
    match config.icons_dir.clone().filter(|dir| dir.is_dir()) {
        Some(dir) => router.route("/icons/{*name}", get(icon).with_state(dir)),
        None => router,
    }
}

/// The display settings of `/api/v1/settings` plus the `languages` the pages have messages for,
/// the names of the `web/lang/*.json` files.
fn page_settings(config: &Config) -> Value {
    let mut languages: Vec<String> = Web::iter()
        .filter_map(|path| {
            path.strip_prefix("lang/")?
                .strip_suffix(".json")
                .map(str::to_owned)
        })
        .collect();
    languages.sort();
    let mut settings = display_settings(config);
    settings["languages"] = json!(languages);
    settings
}

/// The service worker, its cache named after this version so a release drops the old one.
async fn service_worker() -> Response {
    let script = Web::get("sw.js").expect("web/sw.js is embedded");
    let script = String::from_utf8_lossy(&script.data).replace("__VERSION__", VERSION);
    ([(header::CONTENT_TYPE, "application/javascript")], script).into_response()
}

/// The PWA manifest of `page`, installed as "<label> <club name>".
fn manifest(name: &str, theme_color: &str, page: &str, label: &str) -> Value {
    let icons: Vec<Value> = [192, 512]
        .map(|size| {
            json!({
                "src": format!("/icons/icon-{size}.png"),
                "sizes": format!("{size}x{size}"),
                "type": "image/png",
            })
        })
        .into();
    json!({
        "name": format!("PyBall – {label} {name}"),
        "short_name": format!("{label} {name}"),
        "id": format!("/{page}"),
        "scope": format!("/{page}"),
        "start_url": format!("/{page}"),
        "display": "standalone",
        "background_color": theme_color,
        "theme_color": theme_color,
        "icons": icons,
    })
}

/// The `web/` file at `path`, or a 404.
fn embedded(path: &str) -> Response {
    match Web::get(path) {
        Some(file) => file_response(path, file.data.into_owned()),
        None => not_found(),
    }
}

/// The file `name` of the configured icons folder, or a 404, never leaving that folder.
async fn icon(State(dir): State<PathBuf>, extract::Path(name): extract::Path<String>) -> Response {
    let inside = Path::new(&name)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    if !inside {
        return not_found();
    }
    match tokio::fs::read(dir.join(&name)).await {
        Ok(bytes) => file_response(&name, bytes),
        Err(_) => not_found(),
    }
}

/// `bytes` answered with the content type of `path`.
fn file_response(path: &str, bytes: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    ([(header::CONTENT_TYPE, mime.to_string())], bytes).into_response()
}

/// The 404 for a path with no file.
fn not_found() -> Response {
    ApiError::new(StatusCode::NOT_FOUND, "not_found").into_response()
}
