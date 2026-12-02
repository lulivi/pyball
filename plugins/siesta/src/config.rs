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

//! Settings: the plugin API from the environment, the rest from siesta's own
//! `[pyball.plugins.siesta]` table in PyBall's config.toml.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use chrono::{NaiveTime, Weekday};
use chrono_tz::Tz;
use pyball_client::plugin;

use crate::telegram::Telegram;

/// The plugin's table and its folder under `data/plugins/`.
const NAME: &str = "siesta";

/// siesta's settings.
#[derive(Debug)]
pub struct Config {
    /// `PYBALL_API_URL`, ending in `/api/v1`.
    pub api_url: String,
    /// `PYBALL_API_TOKEN`: the plugin's own token, or the manage token by hand.
    pub api_token: String,
    /// The algorithm PyBall builds the teams with, `balanceado` or `random`.
    pub team_algorithm: String,
    /// When the weekly draw runs.
    pub schedule: Schedule,
    /// When the meetup siesta opens after one ends takes place.
    pub next_meetup: Schedule,
    /// Where the siesta list is kept.
    pub state_file: PathBuf,
    /// Where the id of the last handled event is kept.
    pub event_id_file: PathBuf,
    /// The chat draws are posted to; `None` prints them instead.
    pub telegram: Option<Telegram>,
}

/// A weekly day and time: the draw's, or the next meetup's.
#[derive(Debug, Clone, Copy)]
pub struct Schedule {
    /// The day of the week.
    pub weekday: Weekday,
    /// The time of day.
    pub time: NaiveTime,
    /// The time zone `time` is in.
    pub timezone: Tz,
}

impl Config {
    /// Load the settings from `config_path` and the environment.
    pub fn load(config_path: &Path) -> Result<Self> {
        let table = plugin::table(config_path, NAME)?;
        Self::from_table(
            table.as_ref(),
            plugin::env("PYBALL_API_URL"),
            plugin::env("PYBALL_API_TOKEN"),
        )
    }

    /// The settings from the plugin's table `t` and the API's URL and token.
    fn from_table(
        t: Option<&toml::Table>,
        api_url: Option<String>,
        api_token: Option<String>,
    ) -> Result<Self> {
        let api_token = plugin::api_token(api_token)?;

        let team_algorithm = string(t, "team_algorithm")?.unwrap_or_else(|| "balanceado".into());
        if !matches!(team_algorithm.as_str(), "balanceado" | "random") {
            bail!("plugins.siesta.team_algorithm must be \"balanceado\" or \"random\"");
        }

        let weekday = weekday_at(t, "weekday", Weekday::Mon)?;
        let time = time_at(t, "time", "10:00")?;
        let timezone = match string(t, "timezone")? {
            Some(tz) => tz
                .parse::<Tz>()
                .ok()
                .context("plugins.siesta.timezone must be an IANA name, e.g. \"Europe/Madrid\"")?,
            None => chrono_tz::Europe::Madrid,
        };

        Ok(Self {
            api_url: plugin::api_url(api_url),
            api_token,
            team_algorithm,
            schedule: Schedule {
                weekday,
                time,
                timezone,
            },
            next_meetup: Schedule {
                weekday: weekday_at(t, "meetup_weekday", Weekday::Wed)?,
                time: time_at(t, "meetup_time", "20:00")?,
                timezone,
            },
            state_file: plugin::data_dir(NAME).join("state.json"),
            event_id_file: plugin::data_dir(NAME).join("last_event_id"),
            telegram: Telegram::from_table(t, NAME)?,
        })
    }
}

/// The weekday at `key` of the plugin's table, or `default`.
fn weekday_at(t: Option<&toml::Table>, key: &str, default: Weekday) -> Result<Weekday> {
    match string(t, key)? {
        Some(day) => day.parse::<Weekday>().ok().with_context(|| {
            format!("plugins.siesta.{key} must be a day in English, e.g. \"monday\"")
        }),
        None => Ok(default),
    }
}

/// The `HH:MM` time at `key` of the plugin's table, or `default`.
fn time_at(t: Option<&toml::Table>, key: &str, default: &str) -> Result<NaiveTime> {
    let hm = string(t, key)?.unwrap_or_else(|| default.into());
    NaiveTime::parse_from_str(&hm, "%H:%M")
        .with_context(|| format!("plugins.siesta.{key} must be HH:MM, e.g. \"10:00\""))
}

/// The text or number at `key` of the plugin's table.
fn string(t: Option<&toml::Table>, key: &str) -> Result<Option<String>> {
    plugin::string(t, NAME, key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(toml: &str) -> Result<Config> {
        let doc: toml::Table = toml::from_str(toml).unwrap();
        Config::from_table(Some(&doc), None, Some("t".into()))
    }

    #[test]
    fn defaults_to_monday_ten_in_madrid_without_telegram() {
        let cfg = load("").unwrap();
        assert_eq!(cfg.api_url, plugin::DEFAULT_API_URL);
        assert_eq!(cfg.schedule.weekday, Weekday::Mon);
        assert_eq!(cfg.schedule.time.to_string(), "10:00:00");
        assert_eq!(cfg.schedule.timezone, chrono_tz::Europe::Madrid);
        assert_eq!(cfg.next_meetup.weekday, Weekday::Wed);
        assert_eq!(cfg.next_meetup.time.to_string(), "20:00:00");
        assert_eq!(cfg.team_algorithm, "balanceado");
        assert!(cfg.telegram.is_none());
    }

    #[test]
    fn reads_its_own_table() {
        let cfg = load(
            r#"
weekday = "tuesday"
time = "09:30"
timezone = "America/Lima"
meetup_weekday = "thursday"
meetup_time = "19:30"
team_algorithm = "random"

[telegram]
bot_token = "123:abc"
chat_id = -1001234
message_thread_id = 0
"#,
        )
        .unwrap();
        assert_eq!(cfg.schedule.weekday, Weekday::Tue);
        assert_eq!(cfg.schedule.time.to_string(), "09:30:00");
        assert_eq!(cfg.schedule.timezone, chrono_tz::America::Lima);
        assert_eq!(cfg.next_meetup.weekday, Weekday::Thu);
        assert_eq!(cfg.next_meetup.time.to_string(), "19:30:00");
        assert_eq!(cfg.next_meetup.timezone, chrono_tz::America::Lima);
        let tg = cfg.telegram.unwrap();
        assert_eq!(tg.chat_id, "-1001234");
        assert_eq!(tg.thread_id, None, "0 is the group's main chat");
    }

    #[test]
    fn rejects_bad_values_and_a_missing_token() {
        assert!(load("weekday = \"lunes\"").is_err());
        assert!(load("time = \"10h\"").is_err());
        assert!(load("meetup_weekday = \"miercoles\"").is_err());
        assert!(load("meetup_time = \"8pm\"").is_err());
        assert!(load("timezone = \"Madrid\"").is_err());
        assert!(load("team_algorithm = \"aleatorio\"").is_err());
        assert!(Config::from_table(None, None, None).is_err());
    }
}
