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
//! `legacy_stats.json`. Each is read leniently, as the Python core reads it, and written
//! byte for byte as the Python core writes it: 2-space JSON, keys in a fixed order.

use std::collections::HashMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde::de::{DeserializeOwned, Deserializer};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use uuid::Uuid;

/// The `data/` folder of a workspace.
#[derive(Debug, Clone)]
pub struct DataDir {
    root: PathBuf,
    /// The capacity of a stored meetup that has none yet: the club's `meetup_capacity`.
    default_capacity: u32,
}

/// One entry of `players.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub name: String,
    #[serde(default = "regular")]
    pub group: String,
    #[serde(default)]
    pub position: Option<String>,
}

/// One `meetups/<date>.json` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meetup {
    pub id: Uuid,
    pub date: PyDateTime,
    #[serde(default = "parque_central")]
    pub location: String,
    #[serde(default)]
    pub players: Vec<Uuid>,
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub teams: Option<Vec<Team>>,
    #[serde(default)]
    pub matches: Vec<Match>,
    #[serde(default)]
    pub closed: bool,
    pub capacity: u32,
    #[serde(default)]
    pub substitute_search: bool,
}

/// A team of a meetup, named `A`, `B` or `C`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub name: String,
    pub players: Vec<Uuid>,
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub goalkeeper: Option<Uuid>,
}

/// A match between two teams of a meetup, named; its result is `None` while it is played.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Match {
    pub teams_playing: [String; 2],
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub result: Option<MatchResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
    pub score_a: u32,
    pub score_b: u32,
    #[serde(default)]
    pub events: Vec<Goal>,
}

/// A goal; `team` is `A` or `B` of its match's `teams_playing`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub scorer_id: Uuid,
    #[serde(default, deserialize_with = "falsy_as_none")]
    pub assistant_id: Option<Uuid>,
    pub team: String,
    pub timestamp: PyTime,
    #[serde(default)]
    pub is_own_goal: bool,
}

/// `legacy_stats.json`: assists tracked before PyBall, per player id. Read-only.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct LegacyStats {
    #[serde(default)]
    pub players: HashMap<String, LegacyPlayer>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct LegacyPlayer {
    #[serde(default)]
    pub assists_by_match: Vec<LegacyAssists>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LegacyAssists {
    pub date: PyDateTime,
    pub count: u32,
}

/// A date and time as Python's `datetime.isoformat()` writes it: no zone, and
/// microseconds only when there are some.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PyDateTime(pub NaiveDateTime);

/// A time of day as Python's `time.isoformat()` writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PyTime(pub NaiveTime);

/// A `data/` file that could not be read or written.
#[derive(Debug)]
pub struct DataError {
    pub path: PathBuf,
    pub reason: String,
}

impl DataDir {
    pub fn new(root: impl Into<PathBuf>, default_capacity: u32) -> Self {
        Self {
            root: root.into(),
            default_capacity,
        }
    }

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

    fn meetups_dir(&self) -> PathBuf {
        self.root.join("meetups")
    }

    fn meetup_path(&self, date: NaiveDateTime) -> PathBuf {
        self.meetups_dir()
            .join(format!("{}.json", date.format("%Y-%m-%dT%H:%M")))
    }

    /// The meetup in `path`; `None` for an empty object, which Python skips too.
    fn read_meetup(&self, path: &Path) -> Result<Option<Meetup>, DataError> {
        let mut value: Value = read(path)?;
        let Some(fields) = value.as_object_mut().filter(|f| !f.is_empty()) else {
            return Ok(None);
        };
        fields
            .entry("capacity")
            .or_insert(self.default_capacity.into());
        serde_json::from_value(value).map_err(|e| DataError::new(path, e))
    }
}

impl LegacyStats {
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

impl Serialize for PyDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let date = self.0.format("%Y-%m-%dT").to_string();
        serializer.serialize_str(&(date + &iso_time(self.0.time())))
    }
}

impl<'de> Deserialize<'de> for PyDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        PyDateTime::parse(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("not an ISO date: {text}")))
    }
}

impl PyDateTime {
    /// Parse the naive forms Python's `datetime.fromisoformat()` reads.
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

impl Serialize for PyTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&iso_time(self.0))
    }
}

impl<'de> Deserialize<'de> for PyTime {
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

/// Read a field Python reads with `if data.get(key)`: null, `""`, `[]`, `{}`, `0` and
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

fn regular() -> String {
    "regular".to_owned()
}

fn parque_central() -> String {
    "Parque Central".to_owned()
}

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
