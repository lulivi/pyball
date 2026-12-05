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

//! The export and import of the club's data over the page API: `GET /api/export` and `GET
//! /api/export/secrets` download a zip, `POST /api/import` replaces `data/` with one. They
//! take the manage token like every page route that is not `/match`'s.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use chrono::Local;
use serde_json::{Value, json};

use crate::api::{ApiError, ApiState};
use crate::archive::{self, ArchiveError, MAX_UNPACKED};
use crate::settings;

/// The routes of the export and the import.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/export", get(export_plain))
        .route("/api/export/secrets", get(export_secrets))
        .route("/api/import/preview", post(preview))
        .route(
            "/api/import",
            post(import).layer(DefaultBodyLimit::max(MAX_UNPACKED as usize)),
        )
        .with_state(state)
}

/// Download the data and the club's keys of `config.toml`.
async fn export_plain(State(state): State<ApiState>) -> Result<Response, ApiError> {
    download(&state, false).await
}

/// Download the data and the whole `config.toml`, tokens included.
async fn export_secrets(State(state): State<ApiState>) -> Result<Response, ApiError> {
    download(&state, true).await
}

/// Replace `data/` with the zip in `body`: refused untouched when it is not a club's zip,
/// else the old `data/` is saved to `data/backups/` first, then the events are read again
/// and the plugins start over.
async fn import(
    State(state): State<ApiState>,
    Query(query): Query<ImportQuery>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let unpacked = tokio::task::spawn_blocking(move || archive::read(&body))
        .await
        .map_err(internal)?
        .map_err(refused)?;
    let config = unpacked.config.clone();
    let mut plugins = state.plugins.lock().await;
    plugins.stop().await;
    let data = state.data.clone();
    let replaced = tokio::task::spawn_blocking(move || {
        let _locks = data.lock_all();
        archive::replace(data.root(), &unpacked)
    })
    .await
    .map_err(internal)?;
    let reloaded = state.events.reload();
    plugins.resume();
    let backup = replaced.map_err(refused)?;
    reloaded.map_err(internal)?;
    let name = backup.file_name().unwrap_or_default().to_string_lossy();
    let mut answer = json!({ "backup": name });
    if let Some(imported) = config.filter(|_| query.config == "apply") {
        let applied = match settings::plan(&state, &imported).await {
            Ok(plan) => settings::store(&state, &plan["apply"]).await.map(|_| ()),
            Err(error) => Err(error),
        };
        answer["config"] = match applied {
            Ok(()) => json!({ "applied": true }),
            Err(error) => json!({ "applied": false, "code": error.code }),
        };
    }
    Ok(Json(answer))
}

/// What the zip's `config.toml` would change, without importing anything.
async fn preview(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let unpacked = tokio::task::spawn_blocking(move || archive::read(&body))
        .await
        .map_err(internal)?
        .map_err(refused)?;
    match unpacked.config {
        Some(imported) => Ok(Json(settings::plan(&state, &imported).await?)),
        None => Ok(Json(Value::Null)),
    }
}

/// The query of an import.
#[derive(serde::Deserialize)]
struct ImportQuery {
    /// `apply` to also apply the zip's editable settings; anything else leaves them out.
    #[serde(default)]
    config: String,
}

/// The zip of the data and of `config.toml`, as a download.
async fn download(state: &ApiState, secrets: bool) -> Result<Response, ApiError> {
    let data = state.data.root().to_owned();
    let config = state.config.workspace.join("config.toml");
    let zip = tokio::task::spawn_blocking(move || {
        let text = match std::fs::read_to_string(config) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        archive::export(&data, &text, secrets)
    })
    .await
    .map_err(internal)?
    .map_err(refused)?;
    let kind = if secrets { "-secrets" } else { "" };
    let name = format!("pyball{kind}-{}.zip", Local::now().format("%Y-%m-%d"));
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        zip,
    )
        .into_response())
}

/// The 422 of a zip that is refused, or the 500 of a failure on the way.
fn refused(error: ArchiveError) -> ApiError {
    if error.code == "io" || error.code == "config" {
        return internal(error);
    }
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_archive")
        .with(json!({ "reason": error.code, "detail": error.detail }))
}

/// Log `error` and answer a 500.
fn internal(error: impl std::fmt::Display) -> ApiError {
    tracing::error!("{error}");
    ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};
    use std::sync::Arc;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::config::tests::sample_config;
    use crate::data::DataDir;
    use crate::events::EventLog;
    use crate::plugins::Supervisor;

    /// The routes over a workspace holding `players.json` and a one-event log.
    fn app(dir: &std::path::Path) -> (axum::Router, EventLog) {
        let data = dir.join("data");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("players.json"), r#"{"players": []}"#).unwrap();
        std::fs::write(
            dir.join("config.toml"),
            "[pyball.core]\nname = \"C\"\nmanage_token = \"m\"\n",
        )
        .unwrap();
        let events = EventLog::open(&data.join("events.jsonl")).unwrap();
        let mut config = sample_config();
        config.workspace = dir.to_owned();
        let state = ApiState {
            config: Arc::new(config),
            credentials: Arc::default(),
            events: events.clone(),
            plugins: Arc::new(tokio::sync::Mutex::new(Supervisor::start(
                &[],
                Arc::default(),
                "",
                dir.to_owned(),
            ))),
            reload: crate::server::reload_channel().0,
            data: DataDir::new(&data, 10),
        };
        (router(state), events)
    }

    /// A zip holding `files`.
    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[tokio::test]
    async fn the_default_export_has_no_token_and_the_secrets_one_has_it() {
        let dir = tempfile::tempdir().unwrap();
        let (app, _) = app(dir.path());
        for (path, token) in [("/api/export", false), ("/api/export/secrets", true)] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()["content-type"], "application/zip");
            let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let text = String::from_utf8_lossy(&bytes).into_owned();
            assert!(text.contains("config.toml") && text.contains("data/players.json"));
            let unpacked = archive::read(&bytes).unwrap();
            assert!(
                unpacked
                    .files
                    .contains_key(std::path::Path::new("players.json"))
            );
            let mut zip = zip::ZipArchive::new(Cursor::new(bytes.to_vec())).unwrap();
            let mut config = String::new();
            std::io::Read::read_to_string(&mut zip.by_name("config.toml").unwrap(), &mut config)
                .unwrap();
            let active = config.lines().filter(|l| !l.starts_with('#'));
            assert_eq!(
                active.clone().any(|l| l.contains("manage_token")),
                token,
                "{config}"
            );
            assert!(config.contains("manage_token"));
        }
    }

    #[tokio::test]
    async fn an_import_replaces_the_data_and_reloads_the_events() {
        let dir = tempfile::tempdir().unwrap();
        let (app, events) = app(dir.path());
        let event = r#"{"id": 7, "kind": "x"}"#;
        let body = zip_of(&[("data/events.jsonl", &format!("{event}\n"))]);
        let response = app
            .oneshot(Request::post("/api/import").body(Body::from(body)).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(events.last_id(), 7);
        assert!(!dir.path().join("data/players.json").exists());
        let backups: Vec<_> = std::fs::read_dir(dir.path().join("data/backups"))
            .unwrap()
            .collect();
        assert_eq!(backups.len(), 1);
    }

    #[tokio::test]
    async fn a_malicious_zip_is_a_422_that_leaves_the_data_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (app, _) = app(dir.path());
        for body in [zip_of(&[("data/../evil", "x")]), b"nope".to_vec()] {
            let response = app
                .clone()
                .oneshot(Request::post("/api/import").body(Body::from(body)).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            let json: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(json["code"], "invalid_archive");
        }
        assert!(dir.path().join("data/players.json").exists());
        assert!(!dir.path().join("data/backups").exists());
    }
}
