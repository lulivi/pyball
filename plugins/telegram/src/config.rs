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

//! Settings: the plugin API from the environment, the rest from the plugin's own
//! `[pyball.plugins.telegram]` table in PyBall's config.toml.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use pyball_client::plugin;

/// The plugin's table and its folder under `data/plugins/`.
pub const NAME: &str = "telegram";

/// A Telegram message destination: a chat and an optional forum topic.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Chat {
    /// The chat's id; 0 when none is configured.
    pub chat_id: i64,
    /// The forum topic; `None` for the chat's main thread.
    pub thread_id: Option<i64>,
}

impl Chat {
    /// Whether a chat is configured.
    pub fn is_set(&self) -> bool {
        self.chat_id != 0
    }
}

/// Everything the plugin needs to run.
#[derive(Debug)]
pub struct Config {
    /// The plugin API's base URL.
    pub api_url: String,
    /// The plugin's API token.
    pub api_token: String,
    /// The bot's token.
    pub bot_token: String,
    /// The Telegram users who may run admin commands.
    pub admins_ids: Vec<i64>,
    /// Where the regulars' callups go.
    pub regulars_meetups: Chat,
    /// Where the substitutes' callups go.
    pub substitutes_meetups: Chat,
    /// Where the stats image goes after a match; unset posts none.
    pub regulars_stats: Chat,
    /// The plugin's own folder, `data/plugins/telegram/`.
    pub data_dir: PathBuf,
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

    /// The file tracking which message shows each meetup.
    pub fn messages_file(&self) -> PathBuf {
        self.data_dir.join("messages.json")
    }

    /// The file linking Telegram users to players.
    pub fn mapping_file(&self) -> PathBuf {
        self.data_dir.join("telegram-uuid.json")
    }

    /// The file holding the id of the last event handled.
    pub fn event_id_file(&self) -> PathBuf {
        self.data_dir.join("last_event_id")
    }

    /// Whether `user_id` may run admin commands.
    pub fn is_admin(&self, user_id: i64) -> bool {
        self.admins_ids.contains(&user_id)
    }

    /// The settings from the plugin's table `t` and the API's URL and token.
    fn from_table(
        t: Option<&toml::Table>,
        api_url: Option<String>,
        api_token: Option<String>,
    ) -> Result<Self> {
        let regulars = section(t, "regulars", "regulars")?;
        let substitutes = section(t, "substitutes", "substitutes")?;
        let config = Self {
            api_url: plugin::api_url(api_url),
            api_token: plugin::api_token(api_token)?,
            bot_token: plugin::string(t, NAME, "bot_token")?.unwrap_or_default(),
            admins_ids: admins(t)?,
            regulars_meetups: chat(regulars, "regulars", "meetups")?,
            substitutes_meetups: chat(substitutes, "substitutes", "meetups")?,
            regulars_stats: chat(regulars, "regulars", "stats")?,
            data_dir: plugin::data_dir(NAME),
        };
        let missing: Vec<&str> = [
            ("bot_token", !config.bot_token.is_empty()),
            ("admins_ids", !config.admins_ids.is_empty()),
            ("regulars.meetups.chat_id", config.regulars_meetups.is_set()),
            (
                "substitutes.meetups.chat_id",
                config.substitutes_meetups.is_set(),
            ),
        ]
        .into_iter()
        .filter_map(|(key, given)| (!given).then_some(key))
        .collect();
        if !missing.is_empty() {
            bail!("plugins.{NAME} is missing {}", missing.join(", "));
        }
        if !config.regulars_stats.is_set() {
            eprintln!("warning: plugins.{NAME}.regulars.stats is not set: no stats after matches");
        }
        Ok(config)
    }
}

/// The sub-table `key` of `parent`, empty when absent; `path` names it in errors.
fn section<'a>(
    parent: Option<&'a toml::Table>,
    key: &str,
    path: &str,
) -> Result<Option<&'a toml::Table>> {
    match parent.and_then(|t| t.get(key)) {
        None => Ok(None),
        Some(toml::Value::Table(t)) => Ok(Some(t)),
        Some(_) => bail!("plugins.{NAME}.{path} must be a table"),
    }
}

/// The chat of the table `parent_key.key`: `chat_id` and an optional `message_thread_id`.
fn chat(parent: Option<&toml::Table>, parent_key: &str, key: &str) -> Result<Chat> {
    let path = format!("{parent_key}.{key}");
    let table = section(parent, key, &path)?;
    let numbers = || format!("plugins.{NAME}.{path}.chat_id and message_thread_id must be numbers");
    let number = |key: &str| -> Result<Option<i64>> {
        plugin::string(table, &format!("{NAME}.{path}"), key)?
            .map(|n| n.parse().with_context(numbers))
            .transpose()
    };
    Ok(Chat {
        chat_id: number("chat_id")?.unwrap_or(0),
        thread_id: number("message_thread_id")?.filter(|n| *n != 0),
    })
}

/// The `admins_ids` list: Telegram user ids, as numbers or numeric text.
fn admins(t: Option<&toml::Table>) -> Result<Vec<i64>> {
    let Some(value) = t.and_then(|t| t.get("admins_ids")) else {
        return Ok(Vec::new());
    };
    let toml::Value::Array(ids) = value else {
        bail!("plugins.{NAME}.admins_ids must be a list of Telegram user ids");
    };
    ids.iter()
        .map(|id| {
            match id {
                toml::Value::Integer(n) => Some(*n),
                toml::Value::String(s) => s.trim().parse().ok(),
                _ => None,
            }
            .with_context(|| format!("plugins.{NAME}.admins_ids must hold numbers"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"
bot_token = " 1:a "
admins_ids = [1, "2"]
[regulars.meetups]
chat_id = -100
message_thread_id = 7
[regulars.stats]
chat_id = "-200"
message_thread_id = 0
[substitutes.meetups]
chat_id = -300
"#;

    fn load(toml: &str) -> Result<Config> {
        let doc: toml::Table = toml::from_str(toml).unwrap();
        Config::from_table(Some(&doc), None, Some("t".into()))
    }

    #[test]
    fn the_cores_enabled_key_does_not_stop_it() {
        assert!(load(&format!("enabled = false\n{FULL}")).is_ok());
    }

    #[test]
    fn reads_the_plugins_table() {
        let c = load(FULL).unwrap();
        assert_eq!(c.bot_token, "1:a");
        assert_eq!(c.admins_ids, vec![1, 2]);
        assert!(c.is_admin(2) && !c.is_admin(3));
        let chat = |chat_id, thread_id| Chat { chat_id, thread_id };
        assert_eq!(c.regulars_meetups, chat(-100, Some(7)));
        assert_eq!(c.regulars_stats, chat(-200, None), "0 is the main thread");
        assert_eq!(c.substitutes_meetups, chat(-300, None));
        assert_eq!(
            c.messages_file(),
            Path::new("data/plugins/telegram/messages.json")
        );
    }

    #[test]
    fn stats_are_optional_the_rest_is_not() {
        let no_stats = FULL.replace("[regulars.stats]", "[x]");
        assert!(!load(&no_stats).unwrap().regulars_stats.is_set());
        let err = load("bot_token = \"1:a\"").unwrap_err().to_string();
        assert_eq!(
            err,
            "plugins.telegram is missing admins_ids, regulars.meetups.chat_id, \
             substitutes.meetups.chat_id"
        );
    }

    #[test]
    fn rejects_values_of_the_wrong_shape() {
        for bad in [
            FULL.replace("[1, \"2\"]", "\"1\""),
            FULL.replace("[1, \"2\"]", "[\"x\"]"),
            FULL.replace("-300", "\"x\""),
            "regulars = 1\nbot_token = \"1:a\"".to_string(),
        ] {
            assert!(load(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_token_is_required_from_the_environment() {
        let doc: toml::Table = toml::from_str(FULL).unwrap();
        assert!(Config::from_table(Some(&doc), None, None).is_err());
    }
}
