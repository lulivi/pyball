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

//! The HTTP server: its routes, and serving them until SIGINT or SIGTERM.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};

use crate::api::{self, ApiState, Credentials};
use crate::config::Config;
use crate::data::DataDir;
use crate::events::EventLog;
use crate::pages::{self, PageTokens};
use crate::{matches, meetups, players, stats, teams};

/// Serve `config`'s workspace on its `api_port` until SIGINT or SIGTERM.
pub async fn run(config: Config) -> std::io::Result<()> {
    log_startup(&config);
    let events = EventLog::open(&config.data_dir.join("events.jsonl"))?;
    let listener = TcpListener::bind(("0.0.0.0", config.api_port)).await?;
    let stopping = events.clone();
    axum::serve(
        listener,
        app(&config, events).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown().await;
        stopping.close();
    })
    .await
}

/// Every route the core serves. Plugins get their tokens with plugin hosting, so until
/// then only the manage token opens `/api/v1`.
pub fn app(config: &Config, events: EventLog) -> Router {
    let state = ApiState {
        config: Arc::new(config.clone()),
        credentials: Arc::new(Credentials::new(&config.manage_token, vec![])),
        events,
        data: DataDir::new(&config.data_dir, config.meetup_capacity),
    };
    let tokens = PageTokens {
        match_token: config.match_token.clone(),
        manage_token: config.manage_token.clone(),
    };
    Router::new()
        .nest("/api/v1", api::router(state.clone()))
        .merge(meetups::page::router(state.clone()))
        .merge(teams::page::router(state.clone()))
        .merge(matches::page::router(state.clone()))
        .merge(stats::page::router(state.clone()))
        .merge(players::router(state))
        .layer(from_fn_with_state(tokens, pages::check))
}

fn log_startup(config: &Config) {
    let mut lines = vec![
        "Starting PyBall".to_owned(),
        format!("Version: v{}", env!("CARGO_PKG_VERSION")),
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

async fn shutdown() {
    let mut term = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
