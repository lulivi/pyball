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

//! Alerts: core warnings and errors sent to a Telegram chat.
//!
//! Alerts run in the core process and need no plugin, so they keep arriving while every
//! plugin is down, including one that keeps crashing. Events of the `pyball` crate at WARN
//! and above are alerts, and those of any other crate at ERROR. They are queued as they
//! are logged and sent by a thread of their own, so a slow or unreachable Telegram never
//! blocks the server.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

use crate::config::Alerts;

/// How long the same alert stays quiet after it is sent; repeats in between are counted.
pub const REPEAT_WINDOW: Duration = Duration::from_secs(600);

/// The sending thread, which sends what was queued before [`AlertSender::stop`].
pub struct AlertSender {
    /// Where the layer queues alerts, and where `stop` queues its stop.
    queue: mpsc::Sender<Message>,
    /// The sending thread.
    thread: JoinHandle<()>,
}

/// The `tracing` layer that queues each alert for the [`AlertSender`].
pub struct AlertLayer {
    /// Where alerts are queued for the sending thread.
    queue: mpsc::Sender<Message>,
}

/// Start sending to `alerts`' chat: the layer to add to the subscriber and its sender.
pub fn start(alerts: Alerts) -> (AlertLayer, AlertSender) {
    let (queue, received) = mpsc::channel();
    let thread = std::thread::spawn(move || send_all(&alerts, &received));
    let layer = AlertLayer {
        queue: queue.clone(),
    };
    (layer, AlertSender { queue, thread })
}

impl AlertSender {
    /// Send what is queued, then stop.
    pub fn stop(self) {
        let _ = self.queue.send(Message::Stop);
        let _ = self.thread.join();
    }
}

impl<S: Subscriber> Layer<S> for AlertLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let metadata = event.metadata();
        let threshold = if metadata.target().split("::").next() == Some("pyball") {
            Level::WARN
        } else {
            Level::ERROR
        };
        if *metadata.level() > threshold {
            return;
        }
        let mut fields = Fields::default();
        event.record(&mut fields);
        let _ = self.queue.send(Message::Alert(Alert {
            level: *metadata.level(),
            location: format!("{}:{}", metadata.target(), metadata.line().unwrap_or(0)),
            message: fields.message,
            plugin: fields.plugin,
        }));
    }
}

/// One alert, and what makes it the same alert as another: where it was logged and for
/// which plugin.
#[derive(Debug, Clone)]
struct Alert {
    /// The level it was logged at.
    level: Level,
    /// Where it was logged: the target and the line.
    location: String,
    /// What was logged.
    message: String,
    /// The plugin it is about, if any.
    plugin: Option<String>,
}

/// What the sending thread receives.
enum Message {
    /// An alert to send.
    Alert(Alert),
    /// Send what is queued, then stop.
    Stop,
}

/// When each alert was last sent and how many repeats of it were left out since.
#[derive(Default)]
struct Throttle {
    /// When each alert was last sent, by location and plugin.
    last_sent: HashMap<(String, Option<String>), Instant>,
    /// How many repeats of each alert were left out since it was last sent.
    suppressed: HashMap<(String, Option<String>), u32>,
}

/// The fields of a logged event an alert shows.
#[derive(Default)]
struct Fields {
    /// The event's message.
    message: String,
    /// The event's `plugin` field, if any.
    plugin: Option<String>,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "message" => self.message = format!("{value:?}"),
            "plugin" => self.plugin = Some(format!("{value:?}")),
            _ => {}
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "message" => self.message = value.to_owned(),
            "plugin" => self.plugin = Some(value.to_owned()),
            _ => {}
        }
    }
}

impl Throttle {
    /// `None` if `alert` repeats one sent inside [`REPEAT_WINDOW`], counting it; otherwise
    /// how many repeats were left out before it.
    fn admit(&mut self, alert: &Alert, now: Instant) -> Option<u32> {
        let key = (alert.location.clone(), alert.plugin.clone());
        if self
            .last_sent
            .get(&key)
            .is_some_and(|last| now.duration_since(*last) < REPEAT_WINDOW)
        {
            *self.suppressed.entry(key).or_default() += 1;
            return None;
        }
        Some(self.suppressed.get(&key).copied().unwrap_or(0))
    }

    /// Record `alert` as sent at `now`; a failed send leaves it free to retry.
    fn sent(&mut self, alert: &Alert, now: Instant) {
        let key = (alert.location.clone(), alert.plugin.clone());
        self.suppressed.remove(&key);
        self.last_sent.insert(key, now);
    }
}

/// Send each queued alert until [`Message::Stop`].
fn send_all(alerts: &Alerts, received: &mpsc::Receiver<Message>) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into();
    let url = format!("{}/bot{}/sendMessage", alerts.api_url, alerts.bot_token);
    let mut throttle = Throttle::default();
    while let Ok(Message::Alert(alert)) = received.recv() {
        let now = Instant::now();
        let Some(suppressed) = throttle.admit(&alert, now) else {
            continue;
        };
        let mut payload = json!({
            "chat_id": alerts.chat_id,
            "text": text(&alert, suppressed),
            "parse_mode": "MarkdownV2",
        });
        if let Some(thread) = alerts.message_thread_id {
            payload["message_thread_id"] = json!(thread);
        }
        let sent = agent
            .post(&url)
            .header("Content-Type", "application/json")
            .send(payload.to_string());
        match sent {
            Ok(_) => throttle.sent(&alert, now),
            // Not through tracing: a failed alert would be another alert.
            Err(error) => eprintln!("The alert could not be sent: {error}"),
        }
    }
}

/// The MarkdownV2 text of `alert`, saying how many repeats of it were left out.
fn text(alert: &Alert, suppressed: u32) -> String {
    let (emoji, level) = match alert.level {
        Level::ERROR => ("🔴", "ERROR"),
        Level::WARN => ("⚠️", "WARNING"),
        _ => ("ℹ️", "INFO"),
    };
    let message = alert.message.replace("```", "'''");
    let mut text = format!("{emoji} {level}\n`{}`\n```\n{message}\n```", alert.location);
    if suppressed > 0 {
        let _ = write!(text, "\n\\(\\+{suppressed} alertas iguales omitidas\\)");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alert(plugin: Option<&str>) -> Alert {
        Alert {
            level: Level::WARN,
            location: "pyball::plugins:120".into(),
            message: "Plugin x exited with code 1".into(),
            plugin: plugin.map(str::to_owned),
        }
    }

    #[test]
    fn an_alert_shows_its_level_location_and_message() {
        assert_eq!(
            text(&alert(None), 0),
            "⚠️ WARNING\n`pyball::plugins:120`\n```\nPlugin x exited with code 1\n```"
        );
        let mut fenced = alert(None);
        fenced.message = "a ``` b".into();
        assert!(
            text(&fenced, 2).ends_with("```\na ''' b\n```\n\\(\\+2 alertas iguales omitidas\\)")
        );
    }

    #[test]
    fn the_same_alert_is_sent_once_per_window_per_plugin() {
        let mut throttle = Throttle::default();
        let start = Instant::now();
        let (first, second) = (alert(Some("first")), alert(Some("second")));
        assert_eq!(throttle.admit(&first, start), Some(0));
        throttle.sent(&first, start);
        assert_eq!(throttle.admit(&first, start), None);
        assert_eq!(throttle.admit(&first, start), None);
        assert_eq!(throttle.admit(&second, start), Some(0));
        let later = start + REPEAT_WINDOW;
        assert_eq!(throttle.admit(&first, later), Some(2));
        throttle.sent(&first, later);
        assert_eq!(throttle.admit(&first, later + REPEAT_WINDOW), Some(0));
    }

    #[test]
    fn an_unsent_alert_stays_free_to_retry() {
        let mut throttle = Throttle::default();
        let now = Instant::now();
        assert_eq!(throttle.admit(&alert(None), now), Some(0));
        assert_eq!(throttle.admit(&alert(None), now), Some(0));
    }
}
