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

//! The event log, `data/events.jsonl`: every event in order with increasing ids, kept
//! forever and in memory (a club makes a handful a day), and the subscribers that follow
//! it live through `/api/v1/events`.

use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Local, TimeZone, Timelike};
use serde_json::{Map, Value, json};
use tokio::sync::watch;

/// The log; clones share it.
#[derive(Clone)]
pub struct EventLog {
    /// The log's file and events, shared by its clones.
    inner: Arc<Mutex<Inner>>,
    /// The last id appended, and whether the log closed: what wakes the subscribers.
    changes: watch::Sender<(u64, bool)>,
}

/// The log's file and the events it holds.
struct Inner {
    /// The `events.jsonl` file events are appended to.
    path: PathBuf,
    /// Every event, in id order.
    events: Vec<Arc<Value>>,
}

/// A follower of the log from some id on: every later event, in order, exactly once.
pub struct Subscription {
    /// The log followed.
    log: EventLog,
    /// The id of the last event delivered.
    seen: u64,
    /// Events read from the log and not delivered yet.
    pending: VecDeque<Arc<Value>>,
    /// Wakes the subscription when an event is appended or the log closes.
    changes: watch::Receiver<(u64, bool)>,
}

impl EventLog {
    /// Load `path`, creating its folder; a last line torn by a crash mid-append, never
    /// acknowledged to anyone, is dropped from the file.
    pub fn open(path: &Path) -> io::Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let events = read_events(path)?;
        let last = events.last().map_or(0, |e| id_of(e));
        Ok(Self {
            inner: Arc::new(Mutex::new(Inner {
                path: path.to_owned(),
                events,
            })),
            changes: watch::Sender::new((last, false)),
        })
    }

    /// Read the file again, after something else replaced it: the events held are the
    /// file's, and the subscribers are woken.
    pub fn reload(&self) -> io::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        inner.events = read_events(&inner.path)?;
        let last = inner.events.last().map_or(0, |e| id_of(e));
        self.changes.send_modify(|(id, _)| *id = last);
        Ok(())
    }

    /// The id of the latest event, 0 when there is none.
    pub fn last_id(&self) -> u64 {
        self.changes.borrow().0
    }

    /// Persist an event of `kind` about `meetup` (its `MeetupOut`), with `extra` fields
    /// after it, and wake every subscriber.
    pub fn append(
        &self,
        kind: &str,
        meetup: Value,
        extra: Map<String, Value>,
    ) -> io::Result<Arc<Value>> {
        let mut inner = self.inner.lock().unwrap();
        let id = inner.events.last().map_or(0, |e| id_of(e)) + 1;
        let mut event = json!({
            "id": id,
            "type": kind,
            "occurred_at": iso_timestamp(Local::now()),
            "meetup": meetup,
        });
        event.as_object_mut().unwrap().extend(extra);
        let mut line = serde_json::to_string(&event)?;
        line.push('\n');
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&inner.path)?
            .write_all(line.as_bytes())?;
        let event = Arc::new(event);
        inner.events.push(event.clone());
        self.changes.send_modify(|(last, _)| *last = id);
        Ok(event)
    }

    /// Whether the latest event about meetup `id` saw its substitute search open.
    pub fn search_open(&self, id: &str) -> bool {
        let inner = self.inner.lock().unwrap();
        let latest = inner.events.iter().rev().find(|e| e["meetup"]["id"] == id);
        latest.is_some_and(|e| e["meetup"]["substitute_search"] == true)
    }

    /// Follow the log after `seen`, or after its last event for `None`. Every event
    /// appended once this returns is delivered.
    pub fn subscribe(&self, seen: Option<u64>) -> Subscription {
        let _appending = self.inner.lock().unwrap();
        let changes = self.changes.subscribe();
        let last = changes.borrow().0;
        Subscription {
            log: self.clone(),
            seen: seen.unwrap_or(last),
            pending: VecDeque::new(),
            changes,
        }
    }

    /// End every subscription, so shutdown isn't held up by open streams.
    pub fn close(&self) {
        self.changes.send_modify(|(_, closed)| *closed = true);
    }

    /// Every event after the id `seen`.
    fn after(&self, seen: u64) -> Vec<Arc<Value>> {
        let inner = self.inner.lock().unwrap();
        let start = inner.events.partition_point(|e| id_of(e) <= seen);
        inner.events[start..].to_vec()
    }
}

impl Subscription {
    /// The next event, waiting for one if needed; `None` once the log closed and every
    /// event before that was delivered.
    pub async fn next(&mut self) -> Option<Arc<Value>> {
        loop {
            if let Some(event) = self.pending.pop_front() {
                self.seen = id_of(&event);
                return Some(event);
            }
            let closed = self.changes.borrow_and_update().1;
            self.pending.extend(self.log.after(self.seen));
            if self.pending.is_empty() && (closed || self.changes.changed().await.is_err()) {
                return None;
            }
        }
    }
}

/// The events of the log file at `path`, dropping a last line torn by a crash.
fn read_events(path: &Path) -> io::Result<Vec<Arc<Value>>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut lines: Vec<&str> = text
        .split_inclusive('\n')
        .filter(|l| !l.trim().is_empty())
        .collect();
    if lines.last().is_some_and(|l| !l.ends_with('\n')) {
        lines.pop();
        std::fs::write(path, lines.concat())?;
    }
    lines
        .iter()
        .map(|line| serde_json::from_str(line).map(Arc::new))
        .collect::<Result<Vec<Arc<Value>>, _>>()
        .map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {e}", path.display()),
            )
        })
}

/// `now` in ISO 8601: microseconds only when there are some, and `Z` for UTC.
fn iso_timestamp<Tz: TimeZone>(now: DateTime<Tz>) -> String {
    let now = now.fixed_offset();
    let micros = now.nanosecond() / 1000;
    let mut text = now.format("%Y-%m-%dT%H:%M:%S").to_string();
    if micros != 0 {
        text += &format!(".{micros:06}");
    }
    if now.offset().local_minus_utc() == 0 {
        text + "Z"
    } else {
        text + &now.format("%:z").to_string()
    }
}

/// The id of `event`, 0 if it has none.
fn id_of(event: &Value) -> u64 {
    event["id"].as_u64().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn meetup() -> Value {
        json!({ "id": "m" })
    }

    #[tokio::test]
    async fn appends_get_increasing_ids_and_survive_a_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data/events.jsonl");
        let log = EventLog::open(&path).unwrap();
        assert_eq!(log.last_id(), 0);
        log.append("meetup.created", meetup(), Map::new()).unwrap();
        let mut extra = Map::new();
        extra.insert("is_substitute".into(), true.into());
        let second = log.append("player.joined", meetup(), extra).unwrap();
        assert_eq!(second["id"], 2);
        let keys: Vec<&String> = second.as_object().unwrap().keys().collect();
        assert_eq!(
            keys,
            ["id", "type", "occurred_at", "meetup", "is_substitute"]
        );
        assert!(DateTime::parse_from_rfc3339(second["occurred_at"].as_str().unwrap()).is_ok());
        let reloaded = EventLog::open(&path).unwrap();
        assert_eq!(reloaded.last_id(), 2);
        assert_eq!(reloaded.after(1), [second]);
    }

    #[test]
    fn a_torn_last_line_is_dropped_and_blank_lines_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("events.jsonl");
        std::fs::write(&path, "{\"id\": 1}\n\n{\"id\": 2}\n{\"id\": 3, \"ty").unwrap();
        let log = EventLog::open(&path).unwrap();
        assert_eq!(log.last_id(), 2);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\"id\": 1}\n{\"id\": 2}\n"
        );
    }

    #[test]
    fn a_whole_file_is_left_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("events.jsonl");
        let text = "{\"id\": 1, \"type\": \"meetup.created\"}\n";
        std::fs::write(&path, text).unwrap();
        EventLog::open(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }

    #[tokio::test]
    async fn a_subscription_replays_then_follows_and_ends_on_close() {
        let dir = tempfile::tempdir().unwrap();
        let log = EventLog::open(&dir.path().join("events.jsonl")).unwrap();
        for _ in 0..3 {
            log.append("meetup.created", meetup(), Map::new()).unwrap();
        }
        let mut replay = log.subscribe(Some(1));
        let mut live = log.subscribe(None);
        assert_eq!(replay.next().await.unwrap()["id"], 2);
        assert_eq!(replay.next().await.unwrap()["id"], 3);
        let writer = log.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            writer
                .append("meetup.created", meetup(), Map::new())
                .unwrap();
            writer.close();
        });
        assert_eq!(live.next().await.unwrap()["id"], 4);
        assert_eq!(replay.next().await.unwrap()["id"], 4);
        assert!(live.next().await.is_none());
    }

    #[tokio::test]
    async fn a_burst_of_events_is_delivered_whole_and_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let log = EventLog::open(&dir.path().join("events.jsonl")).unwrap();
        let mut live = log.subscribe(None);
        for _ in 0..100 {
            log.append("meetup.created", meetup(), Map::new()).unwrap();
        }
        for id in 1..=100 {
            assert_eq!(live.next().await.unwrap()["id"], id);
        }
    }

    #[test]
    fn occurred_at_has_microseconds_only_when_needed_and_z_for_utc() {
        let at = |text: &str| iso_timestamp(DateTime::parse_from_rfc3339(text).unwrap());
        assert_eq!(
            at("2026-01-01T10:00:00.4+01:00"),
            "2026-01-01T10:00:00.400000+01:00"
        );
        assert_eq!(at("2026-01-01T10:00:00+01:00"), "2026-01-01T10:00:00+01:00");
        assert_eq!(
            at("2026-01-01T10:00:00.000007+00:00"),
            "2026-01-01T10:00:00.000007Z"
        );
    }
}
