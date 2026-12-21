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
    /// The algorithm PyBall builds the teams with, `balanced` or `random`.
    pub team_algorithm: String,
    /// When the weekly draw runs; `None` draws only by hand.
    pub schedule: Option<Schedule>,
    /// Whether to open the club's next meetup when one ends.
    pub open_next_meetup: bool,
    /// Where the siesta list is kept.
    pub state_file: PathBuf,
    /// Where the id of the last handled event is kept.
    pub event_id_file: PathBuf,
    /// The chat draws are posted to; `None` prints them instead.
    pub telegram: Option<Telegram>,
}

/// When the weekly draw runs.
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

        let team_algorithm = string(t, "team_algorithm")?.unwrap_or_else(|| "balanced".into());
        if !matches!(team_algorithm.as_str(), "balanced" | "random") {
            bail!("plugins.siesta.team_algorithm must be \"balanced\" or \"random\"");
        }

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
            schedule: schedule_at(t, "weekday", "time", timezone)?,
            open_next_meetup: match t.and_then(|t| t.get("open_next_meetup")) {
                None => false,
                Some(toml::Value::Boolean(on)) => *on,
                Some(_) => bail!("plugins.siesta.open_next_meetup must be true or false"),
            },
            state_file: plugin::data_dir(NAME).join("state.json"),
            event_id_file: plugin::data_dir(NAME).join("last_event_id"),
            telegram: Telegram::from_table(t, NAME)?,
        })
    }
}

/// The weekday at `day_key` (1 = Monday ... 7 = Sunday) and `HH:MM` time at `time_key` of the plugin's table, both
/// or neither.
fn schedule_at(
    t: Option<&toml::Table>,
    day_key: &str,
    time_key: &str,
    timezone: Tz,
) -> Result<Option<Schedule>> {
    let (day, hm) = match (string(t, day_key)?, string(t, time_key)?) {
        (None, None) => return Ok(None),
        (Some(day), Some(hm)) => (day, hm),
        (Some(_), None) => bail!("plugins.siesta.{day_key} needs plugins.siesta.{time_key}"),
        (None, Some(_)) => bail!("plugins.siesta.{time_key} needs plugins.siesta.{day_key}"),
    };
    let weekday = day
        .parse::<u8>()
        .ok()
        .filter(|n| (1..=7).contains(n))
        .and_then(|n| Weekday::try_from(n - 1).ok())
        .with_context(|| format!("plugins.siesta.{day_key} must be 1 (Monday) to 7 (Sunday)"))?;
    let time = NaiveTime::parse_from_str(&hm, "%H:%M")
        .with_context(|| format!("plugins.siesta.{time_key} must be HH:MM, e.g. \"10:00\""))?;
    Ok(Some(Schedule {
        weekday,
        time,
        timezone,
    }))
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
    fn the_cores_enabled_key_does_not_stop_it() {
        assert!(load("enabled = false\n").is_ok());
    }

    #[test]
    fn draws_and_opens_nothing_on_its_own_by_default() {
        let cfg = load("").unwrap();
        assert_eq!(cfg.api_url, plugin::DEFAULT_API_URL);
        assert!(cfg.schedule.is_none());
        assert!(!cfg.open_next_meetup);
        assert_eq!(cfg.team_algorithm, "balanced");
        assert!(cfg.telegram.is_none());
    }

    #[test]
    fn reads_its_own_table() {
        let cfg = load(
            r#"
weekday = 2
time = "09:30"
timezone = "America/Lima"
open_next_meetup = true
team_algorithm = "random"

[telegram]
bot_token = "123:abc"
chat_id = -1001234
message_thread_id = 0
"#,
        )
        .unwrap();
        let draw = cfg.schedule.unwrap();
        assert_eq!(draw.weekday, Weekday::Tue);
        let sunday = load("weekday = 7\ntime = \"10:00\"").unwrap();
        assert_eq!(sunday.schedule.unwrap().weekday, Weekday::Sun);
        assert_eq!(draw.time.to_string(), "09:30:00");
        assert_eq!(draw.timezone, chrono_tz::America::Lima);
        assert!(cfg.open_next_meetup);
        let tg = cfg.telegram.unwrap();
        assert_eq!(tg.chat_id, "-1001234");
        assert_eq!(tg.thread_id, None, "0 is the group's main chat");
    }

    #[test]
    fn rejects_bad_values_and_a_missing_token() {
        assert!(load("weekday = \"monday\"\ntime = \"10:00\"").is_err());
        assert!(load("weekday = 0\ntime = \"10:00\"").is_err());
        assert!(load("weekday = 8\ntime = \"10:00\"").is_err());
        assert!(load("weekday = 1\ntime = \"10h\"").is_err());
        assert!(load("weekday = 1").is_err(), "a day without a time");
        assert!(load("time = \"10:00\"").is_err(), "a time without a day");
        assert!(load("open_next_meetup = \"yes\"").is_err());
        assert!(load("timezone = \"Madrid\"").is_err());
        assert!(load("team_algorithm = \"aleatorio\"").is_err());
        assert!(Config::from_table(None, None, None).is_err());
    }
}
