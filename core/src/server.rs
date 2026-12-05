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

//! The HTTP server: its routes, and serving them and the plugins until SIGINT or SIGTERM.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::Mutex;

use crate::api::{self, ApiState, Credentials};
use crate::config::Config;
use crate::data::DataDir;
use crate::events::EventLog;
use crate::pages::{self, PageTokens};
use crate::plugins::Supervisor;
use crate::{backup, matches, meetups, players, stats, teams, web};

/// Serve `config`'s workspace on its `api_port`, and run its plugins once it listens,
/// until SIGINT or SIGTERM.
pub async fn run(config: Config) -> std::io::Result<()> {
    log_startup(&config);
    let events = EventLog::open(&config.data_dir.join("events.jsonl"))?;
    let listener = TcpListener::bind(("0.0.0.0", config.api_port)).await?;
    let credentials = Arc::new(Credentials::new(&config.manage_token, &config.plugins));
    let plugins = Arc::new(Mutex::new(Supervisor::start(
        &config.plugins,
        Arc::clone(&credentials),
        &format!("http://127.0.0.1:{}/api/v1", config.api_port),
        config.workspace.clone(),
    )));
    let stopping = events.clone();
    let stopped = Arc::clone(&plugins);
    axum::serve(
        listener,
        app(&config, events, credentials, plugins)
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown().await;
        stopped.lock().await.stop().await;
        stopping.close();
    })
    .await
}

/// Every route the core serves, `/api/v1` opened by `credentials`.
pub fn app(
    config: &Config,
    events: EventLog,
    credentials: Arc<Credentials>,
    plugins: Arc<Mutex<Supervisor>>,
) -> Router {
    let state = ApiState {
        config: Arc::new(config.clone()),
        credentials,
        events,
        plugins,
        data: DataDir::new(&config.data_dir, config.meetup_capacity),
    };
    let tokens = PageTokens {
        match_token: config.match_token.clone(),
        manage_token: config.manage_token.clone(),
        secure: config.base_url.starts_with("https://"),
    };
    Router::new()
        .nest("/api/v1", api::router(state.clone()))
        .merge(meetups::page::router(state.clone()))
        .merge(teams::page::router(state.clone()))
        .merge(matches::page::router(state.clone()))
        .merge(stats::page::router(state.clone()))
        .merge(players::router(state.clone()))
        .merge(backup::router(state))
        .merge(web::router(config))
        .layer(from_fn_with_state(tokens, pages::check))
}

/// Log the version, the URL and the page links.
fn log_startup(config: &Config) {
    let mut lines = vec![
        "Starting PyBall".to_owned(),
        format!("Version: v{}", crate::VERSION),
        format!("URL: {}", config.base_url),
    ];
    if !config.match_token.is_empty() {
        lines.push(format!(
            "    Match url: {}/match?token={}",
            config.base_url, config.match_token
        ));
    }
    if !config.manage_token.is_empty() {
        lines.push(format!(
            "    Manage url: {}/manage?token={}",
            config.base_url, config.manage_token
        ));
    }
    tracing::info!("{}", "*".repeat(40));
    tracing::info!("{}", lines.join("\n* "));
    tracing::info!("{}", "*".repeat(40));
}

/// Wait for Ctrl-C or SIGTERM.
async fn shutdown() {
    let mut term = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
