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
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, mpsc, oneshot, watch};

use crate::api::{self, ApiState, Credentials};
use crate::config::Config;
use crate::data::DataDir;
use crate::events::EventLog;
use crate::pages::{self, PageTokens};
use crate::plugins::Supervisor;
use crate::{backup, matches, meetups, players, settings, signup, stats, teams, web};

/// Asks the running server to reread `config.toml` and restart with it.
#[derive(Clone)]
pub struct Reload(mpsc::Sender<Reply>);

impl Reload {
    /// Reload the configuration, and return once the new server listens. On an `Err` the
    /// previous configuration is running.
    pub async fn trigger(&self) -> Result<(), String> {
        let (reply, answer) = oneshot::channel();
        self.0
            .send(reply)
            .await
            .map_err(|_| "the server is stopped".to_owned())?;
        answer
            .await
            .map_err(|_| "the server stopped before it answered".to_owned())?
    }
}

/// A [`Reload`] handle and the receiver [`run`] listens on.
pub fn reload_channel() -> (Reload, Receiver) {
    let (sender, receiver) = mpsc::channel(1);
    let reload = Reload(sender);
    (
        reload.clone(),
        Receiver(reload, Arc::new(Mutex::new(receiver))),
    )
}

/// The requests of a [`Reload`], for [`run`].
#[derive(Clone)]
pub struct Receiver(Reload, Arc<Mutex<mpsc::Receiver<Reply>>>);

/// Where a reload's outcome goes.
type Reply = oneshot::Sender<Result<(), String>>;

/// Serve `config`'s workspace on its `listen_address` and `api_port`, and run its plugins once
/// it listens, until Ctrl+C, SIGTERM or, on Windows, its console closing. A request on
/// `reloads` rereads the file at `path` and restarts the server and the plugins with it,
/// keeping the listening socket when the address stays: a port given up may not be free again
/// at once. A file that fails to load, or an address that cannot be bound, keeps the previous
/// configuration running.
pub async fn run(path: &Path, config: Config, reloads: Receiver) -> std::io::Result<()> {
    let mut config = config;
    let mut socket = Some(bind(&config)?);
    // One listener for the whole run, so a signal that comes during a reload is kept for the
    // next server instead of being lost between two.
    let (stop, stopping) = watch::channel(false);
    tokio::spawn(async move {
        shutdown().await;
        let _ = stop.send(true);
    });
    loop {
        let held = socket.as_ref().expect("a socket is bound between reloads");
        // Each server gets a handle of its own, which it closes when it stops.
        let listener = held.try_clone()?;
        listener.set_nonblocking(true)?;
        let listener = TcpListener::from_std(listener)?;
        let (next, reply) = match serve(path, &config, listener, &reloads, &stopping).await? {
            End::Stop => return Ok(()),
            End::Reload(next, reply) => (*next, reply),
        };
        if (next.listen_address, next.api_port) != (config.listen_address, config.api_port) {
            let mut bound = bind(&next);
            // One port cannot be held on two addresses, such as 0.0.0.0 and 127.0.0.1: give
            // the socket up only when it is what stands in the way.
            let released = next.api_port == config.api_port
                && matches!(&bound, Err(e) if e.kind() == std::io::ErrorKind::AddrInUse);
            if released {
                socket = None;
                bound = bind_released(&next).await;
            }
            match bound {
                Ok(bound) => socket = Some(bound),
                Err(error) => {
                    let message = format!(
                        "cannot listen on {}:{}: {error}",
                        next.listen_address, next.api_port
                    );
                    tracing::error!("Reload failed: {message}");
                    if released {
                        socket = Some(bind_released(&config).await?);
                    }
                    let _ = reply.send(Err(message));
                    continue;
                }
            }
        }
        config = next;
        let _ = reply.send(Ok(()));
    }
}

/// A socket listening on `config`'s address.
fn bind(config: &Config) -> std::io::Result<std::net::TcpListener> {
    std::net::TcpListener::bind((config.listen_address, config.api_port))
}

/// [`bind`] a port just released, which may still read as in use for a moment: wait up to 5 s.
async fn bind_released(config: &Config) -> std::io::Result<std::net::TcpListener> {
    for _ in 0..50 {
        match bind(config) {
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
            bound => return bound,
        }
    }
    bind(config)
}

/// How a served configuration ended.
enum End {
    /// The process is asked to stop.
    Stop,
    /// A reload: the configuration that loaded, and who waits for the answer.
    Reload(Box<Config>, Reply),
}

/// Serve `config` on `listener` and run its plugins, until `signalled` turns true or a reload.
async fn serve(
    path: &Path,
    config: &Config,
    listener: TcpListener,
    reloads: &Receiver,
    signalled: &watch::Receiver<bool>,
) -> std::io::Result<End> {
    log_startup(config);
    let events = EventLog::open(&config.data_dir.join("events.jsonl"))?;
    let credentials = Arc::new(Credentials::new(&config.manage_token, &config.plugins));
    let plugins = Arc::new(Mutex::new(Supervisor::start(
        &config.plugins,
        Arc::clone(&credentials),
        &config.plugin_api_url(),
        config.workspace.clone(),
    )));
    let stopping = events.clone();
    let stopped = Arc::clone(&plugins);
    let end = Arc::new(std::sync::Mutex::new(None));
    let ended = Arc::clone(&end);
    let (path, reloads, signalled) = (path.to_owned(), reloads.clone(), signalled.clone());
    axum::serve(
        listener,
        app(config, events, credentials, plugins, reloads.0.clone())
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        *ended.lock().unwrap() = Some(next_end(&path, &reloads, signalled).await);
        stopped.lock().await.stop().await;
        stopping.close();
    })
    .await?;
    let end = end.lock().unwrap().take();
    Ok(end.unwrap_or(End::Stop))
}

/// Wait for `signalled` to turn true, or for a reload whose file loads; answer the ones that
/// don't.
async fn next_end(path: &Path, reloads: &Receiver, mut signalled: watch::Receiver<bool>) -> End {
    let mut reloads = reloads.1.lock().await;
    loop {
        tokio::select! {
            _ = signalled.wait_for(|stop| *stop) => return End::Stop,
            Some(reply) = reloads.recv() => match Config::load(path) {
                Ok(config) => return End::Reload(Box::new(config), reply),
                Err(error) => {
                    tracing::error!("Reload failed: {error}");
                    let _ = reply.send(Err(error.to_string()));
                }
            },
        }
    }
}

/// Every route the core serves, `/api/v1` opened by `credentials`.
pub fn app(
    config: &Config,
    events: EventLog,
    credentials: Arc<Credentials>,
    plugins: Arc<Mutex<Supervisor>>,
    reload: Reload,
) -> Router {
    let state = ApiState {
        config: Arc::new(config.clone()),
        credentials,
        events,
        plugins,
        reload,
        data: DataDir::new(&config.data_dir, config.meetup_capacity),
    };
    let tokens = PageTokens {
        match_token: config.match_token.clone(),
        manage_token: config.manage_token.clone(),
        secure: config.base_url.starts_with("https://"),
        messages: config.messages.clone(),
    };
    Router::new()
        .nest("/api/v1", api::router(state.clone()))
        .merge(meetups::page::router(state.clone()))
        .merge(teams::page::router(state.clone()))
        .merge(matches::page::router(state.clone()))
        .merge(stats::page::router(state.clone()))
        .merge(players::router(state.clone()))
        .merge(backup::router(state.clone()))
        .merge(settings::router(state.clone()))
        .merge(signup::router(state))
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
    if config.signup_enabled {
        lines.push(format!(
            "    Signup url: {}/signup?token={}",
            config.base_url, config.signup_token
        ));
    }
    tracing::info!("{}", "*".repeat(40));
    tracing::info!("{}", lines.join("\n* "));
    tracing::info!("{}", "*".repeat(40));
}

/// Wait for Ctrl-C or SIGTERM.
#[cfg(unix)]
async fn shutdown() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}

/// Wait for Ctrl-C or the console closing.
#[cfg(windows)]
async fn shutdown() {
    let mut close = tokio::signal::windows::ctrl_close().expect("cannot listen for a close");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = close.recv() => {}
    }
}
