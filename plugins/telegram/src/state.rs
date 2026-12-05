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

//! The plugin's own state in `data/plugins/telegram/`: tracked messages and linked users.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use pyball_client::plugin::write_atomic;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Which callup of a meetup a message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatType {
    /// The regulars' callup.
    Regular,
    /// The substitutes' callup.
    Substitute,
}

/// The Telegram message showing a meetup in one chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackedMessage {
    #[allow(clippy::missing_docs_in_private_items)]
    pub chat_id: i64,
    #[allow(clippy::missing_docs_in_private_items)]
    pub thread_id: Option<i64>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub message_id: i64,
}

/// What each meetup date's entry holds: its callup messages, one per chat type.
type Entry = BTreeMap<ChatType, TrackedMessage>;

/// Maps each meetup date to the callup messages showing it.
///
/// Keys are `YYYY-MM-DDTHH:MM`: `{"2026-04-15T20:00": {"regular": {...}}}`.
pub struct MessageStore(PathBuf);

impl MessageStore {
    /// Keep the store in `path`, created on the first write.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// Track `message` as the one showing the meetup at `date` in `chat`.
    pub fn save(&self, date: &str, chat: ChatType, message: TrackedMessage) -> Result<()> {
        let mut data: BTreeMap<String, Entry> = read_json(&self.0)?;
        data.entry(key(date)).or_default().insert(chat, message);
        write_json(&self.0, &data)
    }

    /// The message showing the meetup at `date` in `chat`, if any.
    pub fn get(&self, date: &str, chat: ChatType) -> Result<Option<TrackedMessage>> {
        let mut data: BTreeMap<String, Entry> = read_json(&self.0)?;
        Ok(data.remove(&key(date)).and_then(|mut e| e.remove(&chat)))
    }

    /// Stop tracking the message of the meetup at `date` in `chat`.
    pub fn delete(&self, date: &str, chat: ChatType) -> Result<()> {
        let mut data: BTreeMap<String, Entry> = read_json(&self.0)?;
        let key = key(date);
        let Some(entry) = data.get_mut(&key) else {
            return Ok(());
        };
        if entry.remove(&chat).is_some() {
            if entry.is_empty() {
                data.remove(&key);
            }
            write_json(&self.0, &data)?;
        }
        Ok(())
    }

    /// Move the messages of a meetup whose date changed.
    pub fn rename_date(&self, old: &str, new: &str) -> Result<()> {
        let mut data: BTreeMap<String, Entry> = read_json(&self.0)?;
        if let Some(entry) = data.remove(&key(old)) {
            data.insert(key(new), entry);
            write_json(&self.0, &data)?;
        }
        Ok(())
    }
}

/// Links Telegram user ids to player ids: `{"<telegram id>": "<player id>"}`.
pub struct LinkStore(PathBuf);

impl LinkStore {
    /// Keep the store in `path`, created on the first write.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// The player linked to `telegram_id`, if any.
    pub fn player_id(&self, telegram_id: i64) -> Result<Option<String>> {
        let mut data: BTreeMap<String, String> = read_json(&self.0)?;
        Ok(data.remove(&telegram_id.to_string()))
    }

    /// The Telegram user linked to `player_id`, if any.
    pub fn telegram_id(&self, player_id: &str) -> Result<Option<i64>> {
        let data: BTreeMap<String, String> = read_json(&self.0)?;
        data.into_iter()
            .find(|(_, linked)| linked == player_id)
            .map(|(id, _)| id.parse().with_context(|| format!("telegram id {id}")))
            .transpose()
    }

    /// Link `telegram_id` to `player_id`.
    pub fn link(&self, telegram_id: i64, player_id: &str) -> Result<()> {
        let mut data: BTreeMap<String, String> = read_json(&self.0)?;
        data.insert(telegram_id.to_string(), player_id.to_owned());
        write_json(&self.0, &data)
    }

    /// Remove the link of `telegram_id`.
    pub fn unlink(&self, telegram_id: i64) -> Result<()> {
        let mut data: BTreeMap<String, String> = read_json(&self.0)?;
        if data.remove(&telegram_id.to_string()).is_some() {
            write_json(&self.0, &data)?;
        }
        Ok(())
    }
}

/// The store key of a meetup date, `YYYY-MM-DDTHH:MM`: PyBall's `YYYY-MM-DDTHH:MM:SS`
/// without its seconds.
fn key(date: &str) -> String {
    date.chars().take(16).collect()
}

/// The JSON object at `path`; empty before the first write.
fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    if !path.exists() {
        return Ok(T::default());
    }
    let raw = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&raw).with_context(|| format!("parsing {}", path.display()))
}

/// Write `data` to `path`, indented, through a temp file.
fn write_json<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    write_atomic(path, &serde_json::to_string_pretty(data)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("telegram-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn message(id: i64) -> TrackedMessage {
        TrackedMessage {
            chat_id: -1,
            thread_id: None,
            message_id: id,
        }
    }

    #[test]
    fn tracks_one_message_per_chat_type_and_meetup_date() {
        let dir = dir("messages");
        let store = MessageStore::new(dir.join("messages.json"));
        let date = "2026-04-15T20:00:00";
        assert_eq!(store.get(date, ChatType::Regular).unwrap(), None);
        store.save(date, ChatType::Regular, message(1)).unwrap();
        store.save(date, ChatType::Substitute, message(2)).unwrap();
        assert_eq!(
            store.get(date, ChatType::Regular).unwrap(),
            Some(message(1))
        );
        assert_eq!(
            store.get(date, ChatType::Substitute).unwrap(),
            Some(message(2))
        );

        store.rename_date(date, "2026-04-16T21:30:00").unwrap();
        assert_eq!(store.get(date, ChatType::Regular).unwrap(), None);
        let moved = "2026-04-16T21:30:00";
        assert_eq!(
            store.get(moved, ChatType::Regular).unwrap(),
            Some(message(1))
        );

        store.delete(moved, ChatType::Regular).unwrap();
        store.delete(moved, ChatType::Substitute).unwrap();
        assert_eq!(fs::read_to_string(dir.join("messages.json")).unwrap(), "{}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keeps_the_file_format_of_the_state_files() {
        let dir = dir("format");
        let path = dir.join("messages.json");
        MessageStore::new(path.clone())
            .save("2026-04-15T20:00:00", ChatType::Regular, message(5))
            .unwrap();
        let written: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            written,
            serde_json::json!({"2026-04-15T20:00": {"regular":
                {"chat_id": -1, "thread_id": null, "message_id": 5}}})
        );
        fs::write(
            &path,
            r#"{"2026-04-15T20:00": {"substitute": {"chat_id": 3, "message_id": 9}}}"#,
        )
        .unwrap();
        let got = MessageStore::new(path).get("2026-04-15T20:00:00", ChatType::Substitute);
        assert_eq!(
            got.unwrap(),
            Some(TrackedMessage {
                chat_id: 3,
                thread_id: None,
                message_id: 9
            })
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn links_telegram_users_to_players() {
        let dir = dir("links");
        let links = LinkStore::new(dir.join("telegram-uuid.json"));
        assert_eq!(links.player_id(7).unwrap(), None);
        links.link(7, "p1").unwrap();
        assert_eq!(links.player_id(7).unwrap().as_deref(), Some("p1"));
        assert_eq!(links.telegram_id("p1").unwrap(), Some(7));
        assert_eq!(links.telegram_id("p2").unwrap(), None);
        links.unlink(7).unwrap();
        assert_eq!(links.player_id(7).unwrap(), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
