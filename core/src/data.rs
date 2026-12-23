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

//! The `data/` files the core owns: `players.json`, `meetups/<date>.json` and
//! `legacy_stats.json`. Each is read leniently, with defaults for missing fields, and
//! written in one exact form: 2-space JSON, keys in a fixed order, UTF-8 text.

use std::collections::HashMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde::de::{DeserializeOwned, Deserializer};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use uuid::Uuid;

/// The file of `data/` holding the claims of the signup page. Their cookies belong to this
/// server's address, so exports leave it out and imports keep it.
pub const SIGNUP_CLAIMS: &str = "signup_claims.json";

/// The `data/` folder of a workspace.
#[derive(Debug, Clone)]
pub struct DataDir {
    /// The `data/` folder itself.
    root: PathBuf,
    /// The capacity of a stored meetup that has none yet: the club's `meetup_capacity`.
    default_capacity: u32,
    /// Held across each read-modify-write of `players.json`, so no update is lost.
    players_lock: Arc<Mutex<()>>,
    /// Held across each change of `meetups/`, so no update is lost.
    meetups_lock: Arc<Mutex<()>>,
    /// Held across each read-modify-write of `signup_claims.json`, so no claim is lost.
    claims_lock: Arc<Mutex<()>>,
}

/// One entry of `signup_claims.json`: the browser that joins and leaves for a player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Claim {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub player_id: Uuid,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub claimed_at: IsoDateTime,
    /// The token in the browser's cookie.
    pub token: String,
}

/// One entry of `players.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub id: Uuid,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub name: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub group: Group,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub position: Option<Position>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<u8>,
}

/// Whether a player is a regular or a substitute.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[default]
    Regular,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Substitute,
}

/// Where a player usually plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Portero,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Defensa,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Centrocampista,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Delantero,
}

/// One `meetups/<date>.json` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meetup {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub id: Uuid,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub date: IsoDateTime,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default = "parque_central")]
    pub location: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub players: Vec<Uuid>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub teams: Option<Vec<Team>>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub matches: Vec<Match>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub closed: bool,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub capacity: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub substitute_search: bool,
}

/// A team of a meetup, named `A`, `B` or `C`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub name: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub players: Vec<Uuid>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub goalkeeper: Option<Uuid>,
}

/// A match between two teams of a meetup, named; its result is `None` while it is played.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Match {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub teams_playing: [String; 2],
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub result: Option<MatchResult>,
}

/// A played match's score and goals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub score_a: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub score_b: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub events: Vec<Goal>,
}

/// A goal; `team` is `A` or `B` of its match's `teams_playing`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub scorer_id: Uuid,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub assistant_id: Option<Uuid>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub team: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub timestamp: IsoTime,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub is_own_goal: bool,
}

/// `legacy_stats.json`: assists tracked before PyBall, per player id. Read-only.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct LegacyStats {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub players: HashMap<String, LegacyPlayer>,
}

/// One player of `legacy_stats.json`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct LegacyPlayer {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub assists_by_match: Vec<LegacyAssists>,
}

/// The assists of one player in one meetup before PyBall.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LegacyAssists {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub date: IsoDateTime,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub count: u32,
}

/// A date and time in ISO 8601 with no zone, written with microseconds only when there
/// are some.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IsoDateTime(pub NaiveDateTime);

/// A time of day in ISO 8601, written like [`IsoDateTime`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IsoTime(pub NaiveTime);

/// A `data/` file that could not be read or written.
#[derive(Debug)]
pub struct DataError {
    /// The file.
    pub path: PathBuf,
    /// Why it could not be read or written.
    pub reason: String,
}

impl DataDir {
    /// The `data/` folder at `root`, giving meetups with no capacity `default_capacity`.
    pub fn new(root: impl Into<PathBuf>, default_capacity: u32) -> Self {
        Self {
            root: root.into(),
            default_capacity,
            players_lock: Arc::default(),
            meetups_lock: Arc::default(),
            claims_lock: Arc::default(),
        }
    }

    /// The `data/` folder itself.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every player; an empty list when `players.json` doesn't exist yet.
    pub fn players(&self) -> Result<Vec<Player>, DataError> {
        #[derive(Deserialize)]
        struct File {
            #[serde(default)]
            players: Vec<Player>,
        }
        let path = self.root.join("players.json");
        if !path.exists() {
            return Ok(vec![]);
        }
        Ok(read::<File>(&path)?.players)
    }

    /// Replace `players.json` with `players`.
    pub fn save_players(&self, players: &[Player]) -> Result<(), DataError> {
        #[derive(Serialize)]
        struct File<'a> {
            players: &'a [Player],
        }
        write(&self.root.join("players.json"), &File { players })
    }

    /// Run `change` on every player and save them if it succeeds, with no other update of
    /// `players.json` in between.
    pub fn update_players<T, E: From<DataError>>(
        &self,
        change: impl FnOnce(&mut Vec<Player>) -> Result<T, E>,
    ) -> Result<T, E> {
        let _guard = self.players_lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut players = self.players()?;
        let result = change(&mut players)?;
        self.save_players(&players)?;
        Ok(result)
    }

    /// Every claim of the signup page; none when `signup_claims.json` doesn't exist yet.
    pub fn claims(&self) -> Result<Vec<Claim>, DataError> {
        let path = self.root.join(SIGNUP_CLAIMS);
        if !path.exists() {
            return Ok(vec![]);
        }
        read(&path)
    }

    /// Run `change` on every claim and save them if it succeeds, with no other update of
    /// `signup_claims.json` in between.
    pub fn update_claims<T, E: From<DataError>>(
        &self,
        change: impl FnOnce(&mut Vec<Claim>) -> Result<T, E>,
    ) -> Result<T, E> {
        let _guard = self.claims_lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut claims = self.claims()?;
        let result = change(&mut claims)?;
        write(&self.root.join(SIGNUP_CLAIMS), &claims)?;
        Ok(result)
    }

    /// Every meetup, by date.
    pub fn meetups(&self) -> Result<Vec<Meetup>, DataError> {
        let dir = self.meetups_dir();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(DataError::new(&dir, e)),
        };
        let mut meetups = vec![];
        for entry in entries {
            let path = entry.map_err(|e| DataError::new(&dir, e))?.path();
            if path.extension().is_some_and(|e| e == "json")
                && let Some(meetup) = self.read_meetup(&path)?
            {
                meetups.push(meetup);
            }
        }
        meetups.sort_by_key(|m| m.date);
        Ok(meetups)
    }

    /// The meetup at `date`, to the minute, if any.
    pub fn meetup_at(&self, date: NaiveDateTime) -> Result<Option<Meetup>, DataError> {
        let path = self.meetup_path(date);
        if !path.exists() {
            return Ok(None);
        }
        self.read_meetup(&path)
    }

    /// Hold `meetups/` for one change: read, write and record it before dropping the guard.
    pub fn lock_meetups(&self) -> MutexGuard<'_, ()> {
        self.meetups_lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Hold `meetups/` and `players.json` both, to replace the whole folder.
    pub fn lock_all(&self) -> (MutexGuard<'_, ()>, MutexGuard<'_, ()>) {
        (
            self.lock_meetups(),
            self.players_lock.lock().unwrap_or_else(|e| e.into_inner()),
        )
    }

    /// Delete the file of the meetup at `date`, if any.
    pub fn delete_meetup(&self, date: NaiveDateTime) -> Result<(), DataError> {
        let path = self.meetup_path(date);
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(DataError::new(&path, e)),
            _ => Ok(()),
        }
    }

    /// Write `meetup` to the file named after its date.
    pub fn save_meetup(&self, meetup: &Meetup) -> Result<(), DataError> {
        std::fs::create_dir_all(self.meetups_dir())
            .map_err(|e| DataError::new(&self.meetups_dir(), e))?;
        write(&self.meetup_path(meetup.date.0), meetup)
    }

    /// `legacy_stats.json`, empty when the file doesn't exist.
    pub fn legacy_stats(&self) -> Result<LegacyStats, DataError> {
        let path = self.root.join("legacy_stats.json");
        if !path.exists() {
            return Ok(LegacyStats::default());
        }
        read(&path)
    }

    /// The `meetups/` folder.
    fn meetups_dir(&self) -> PathBuf {
        self.root.join("meetups")
    }

    /// The file of the meetup on `date`.
    fn meetup_path(&self, date: NaiveDateTime) -> PathBuf {
        self.meetups_dir()
            .join(format!("{}.json", date.format("%Y%m%dT%H%M")))
    }

    /// The meetup in `path`; `None` for an empty object, which holds no meetup.
    fn read_meetup(&self, path: &Path) -> Result<Option<Meetup>, DataError> {
        parse_meetup(read(path)?, self.default_capacity).map_err(|e| DataError::new(path, e))
    }
}

/// The meetup in `value`, read as the core does: `None` for an empty object, which holds no
/// meetup, and `default_capacity` for a meetup that has no capacity yet.
pub fn parse_meetup(mut value: Value, default_capacity: u32) -> serde_json::Result<Option<Meetup>> {
    let Some(fields) = value.as_object_mut().filter(|f| !f.is_empty()) else {
        return Ok(None);
    };
    fields.entry("capacity").or_insert(default_capacity.into());
    serde_json::from_value(value).map(Some)
}

impl LegacyStats {
    /// The assists of `player_id` in the match at `date`, 0 if none were tracked.
    pub fn assists_at(&self, player_id: &str, date: NaiveDateTime) -> u32 {
        self.players.get(player_id).map_or(0, |p| {
            p.assists_by_match
                .iter()
                .find(|a| a.date.0 == date)
                .map_or(0, |a| a.count)
        })
    }

    /// The assists of `player_id`, counting only matches on or after `since` if given.
    pub fn assists(&self, player_id: &str, since: Option<NaiveDateTime>) -> u32 {
        self.players.get(player_id).map_or(0, |p| {
            p.assists_by_match
                .iter()
                .filter(|a| since.is_none_or(|since| a.date.0 >= since))
                .map(|a| a.count)
                .sum()
        })
    }
}

impl DataError {
    /// The error for `path`, failing for `reason`.
    fn new(path: &Path, reason: impl fmt::Display) -> Self {
        Self {
            path: path.to_owned(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.reason)
    }
}

impl std::error::Error for DataError {}

impl Serialize for IsoDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let date = self.0.format("%Y-%m-%dT").to_string();
        serializer.serialize_str(&(date + &iso_time(self.0.time())))
    }
}

impl<'de> Deserialize<'de> for IsoDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        IsoDateTime::parse(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("not an ISO date: {text}")))
    }
}

impl IsoDateTime {
    /// Parse an ISO 8601 date, with or without a time, seconds and fraction.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        for format in [
            "%Y-%m-%dT%H:%M:%S%.f",
            "%Y-%m-%dT%H:%M",
            "%Y-%m-%d %H:%M:%S%.f",
            "%Y-%m-%d %H:%M",
        ] {
            if let Ok(date) = NaiveDateTime::parse_from_str(text, format) {
                return Some(Self(date));
            }
        }
        let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
        Some(Self(date.and_time(NaiveTime::MIN)))
    }
}

impl Serialize for IsoTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&iso_time(self.0))
    }
}

impl<'de> Deserialize<'de> for IsoTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        ["%H:%M:%S%.f", "%H:%M"]
            .iter()
            .find_map(|format| NaiveTime::parse_from_str(text.trim(), format).ok())
            .map(Self)
            .ok_or_else(|| serde::de::Error::custom(format!("not an ISO time: {text}")))
    }
}

/// `HH:MM:SS`, with `.ffffff` only when the microseconds are not zero.
fn iso_time(time: NaiveTime) -> String {
    let micros = time.nanosecond() / 1000;
    let base = time.format("%H:%M:%S").to_string();
    if micros == 0 {
        base
    } else {
        format!("{base}.{micros:06}")
    }
}

/// Read an optional field where any empty value means none: null, `""`, `[]`, `{}`, `0` and
/// `false` all mean none.
fn falsy_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let value = Value::deserialize(deserializer)?;
    let falsy = match &value {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    };
    if falsy {
        return Ok(None);
    }
    serde_json::from_value(value)
        .map(Some)
        .map_err(serde::de::Error::custom)
}

/// The location of a meetup that has none.
fn parque_central() -> String {
    "Parque Central".to_owned()
}

/// Read and decode the JSON file at `path`.
fn read<T: DeserializeOwned>(path: &Path) -> Result<T, DataError> {
    let text = std::fs::read_to_string(path).map_err(|e| DataError::new(path, e))?;
    serde_json::from_str(&text).map_err(|e| DataError::new(path, e))
}

/// Write `value` to `path` through a temporary file beside it, so a crash mid-write leaves
/// the old file whole.
fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), DataError> {
    let text = serde_json::to_string_pretty(value).map_err(|e| DataError::new(path, e))?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    std::fs::write(&temporary, text).map_err(|e| DataError::new(path, e))?;
    std::fs::rename(&temporary, path).map_err(|e| DataError::new(path, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(n: u128, name: &str) -> Player {
        Player {
            id: Uuid::from_u128(n),
            name: name.to_owned(),
            group: Group::Regular,
            position: None,
            skill: None,
        }
    }

    #[test]
    fn an_update_saves_only_when_it_succeeds() {
        let dir = tempfile::tempdir().unwrap();
        let data = DataDir::new(dir.path(), 10);
        data.update_players(|players| {
            players.push(player(1, "Ana"));
            Ok::<_, DataError>(())
        })
        .unwrap();
        let refused: Result<(), DataError> = data.update_players(|players| {
            players.clear();
            Err(DataError::new(dir.path(), "refused"))
        });
        assert!(refused.is_err());
        assert_eq!(data.players().unwrap(), [player(1, "Ana")]);
    }

    #[test]
    fn concurrent_updates_are_never_lost() {
        let dir = tempfile::tempdir().unwrap();
        let data = DataDir::new(dir.path(), 10);
        let threads: Vec<_> = (0..8)
            .map(|n| {
                let data = data.clone();
                std::thread::spawn(move || {
                    data.update_players(|players| {
                        players.push(player(n, "Ana"));
                        Ok::<_, DataError>(())
                    })
                    .unwrap()
                })
            })
            .collect();
        threads.into_iter().for_each(|t| t.join().unwrap());
        assert_eq!(data.players().unwrap().len(), 8);
    }

    #[test]
    fn an_unknown_group_or_position_does_not_load() {
        let dir = tempfile::tempdir().unwrap();
        let data = DataDir::new(dir.path(), 10);
        let id = Uuid::from_u128(1);
        for entry in [
            format!(r#"{{"id": "{id}", "name": "Ana", "group": "titular"}}"#),
            format!(r#"{{"id": "{id}", "name": "Ana", "position": "líbero"}}"#),
        ] {
            let text = format!(r#"{{"players": [{entry}]}}"#);
            std::fs::write(dir.path().join("players.json"), text).unwrap();
            assert!(data.players().is_err(), "{entry}");
        }
    }
}
