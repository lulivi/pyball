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

//! `config.toml`: the `[pyball.core]`, `[pyball.plugins.*]` and `[pyball.alerts.telegram]`
//! tables, each `[pyball.core]` and alert key overridable by `PYBALL_<SECTION>_<KEY>`, with
//! their defaults and validation; refusals are in English.

use std::collections::BTreeSet;
use std::fmt;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use chrono::Weekday;

use crate::messages::Messages;
use toml::{Table, Value};

/// The scopes a plugin may be granted.
pub const PLUGIN_SCOPES: [&str; 4] = [
    "players:read",
    "players:write",
    "meetups:read",
    "meetups:write",
];

/// The team colors a club may choose, with their background, text color and emoji.
pub const COLOR_PALETTE: [(&str, &str, &str, &str); 9] = [
    ("white", "#e4e4e7", "#27272a", "⚪"),
    ("black", "#27272a", "#e4e4e7", "⚫"),
    ("red", "#b91c1c", "#fff1f2", "🔴"),
    ("orange", "#ea580c", "#ffffff", "🟠"),
    ("yellow", "#fbbf24", "#422006", "🟡"),
    ("green", "#16a34a", "#f0fdf4", "🟢"),
    ("blue", "#1d4ed8", "#eff6ff", "🔵"),
    ("purple", "#7e22ce", "#faf5ff", "🟣"),
    ("brown", "#92400e", "#fef3c7", "🟤"),
];

/// The `[pyball.core]` keys, required unless they have a default.
const CORE_KEYS: [&str; 17] = [
    "location",
    "name",
    "default_week_day",
    "default_hour",
    "base_url",
    "team_colors",
    "locale",
    "display_date_format",
    "data_dir",
    "api_port",
    "listen_address",
    "match_token",
    "manage_token",
    "signup_enabled",
    "signup_token",
    "icons_dir",
    "meetup_capacity",
];

/// The fewest characters of `match_token`: few enough to type on a tablet.
const MIN_MATCH_TOKEN: usize = 8;
/// The fewest characters of `manage_token` and `signup_token`: a UUID without its dashes.
const MIN_TOKEN: usize = 32;

/// The first key holding a token in `value`, at any depth.
pub fn first_token(value: &Value) -> Option<String> {
    let table = value.as_table()?;
    table.iter().find_map(|(key, value)| {
        if key.contains("token") {
            Some(key.clone())
        } else {
            first_token(value)
        }
    })
}

/// How many keys hold a token in `value`, at any depth.
pub fn count_tokens(value: &Value) -> usize {
    value.as_table().map_or(0, |table| {
        table
            .iter()
            .map(|(key, value)| usize::from(key.contains("token")) + count_tokens(value))
            .sum()
    })
}

/// `value` without the keys holding a token, at any depth.
pub fn without_tokens(value: &Value) -> Value {
    match value {
        Value::Table(table) => Value::Table(
            table
                .iter()
                .filter(|(key, _)| !key.contains("token"))
                .map(|(key, value)| (key.clone(), without_tokens(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The `[pyball.core]` keys a manager may change from `/manage`: the club's own.
pub const EDITABLE_CORE: [&str; 8] = [
    "location",
    "name",
    "default_week_day",
    "default_hour",
    "team_colors",
    "locale",
    "display_date_format",
    "meetup_capacity",
];

/// The keys of a `[pyball.plugins.<name>]` table that belong to the core: what the plugin
/// runs, what it may do and whether it is turned off.
const PLUGIN_LOCKED: [&str; 3] = ["command", "scopes", "enabled"];

/// Whether `key` of a `[pyball.plugins.<name>]` table is the plugin's own setting, which
/// `/manage` edits as text or a form: any key but the core's and its tokens.
pub fn plugin_key_editable(key: &str) -> bool {
    !PLUGIN_LOCKED.contains(&key) && !key.contains("token")
}

/// Where `config.toml` is explained, appended to the errors of a missing or incomplete one.
const SETUP_HINT: &str =
    "See the setup guide: https://github.com/lulivi/pyball/blob/main/docs/setup.md";

/// Everything `config.toml` configures, relative paths resolved against its folder.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub location: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub name: String,
    /// Read as `1` (Monday) to `7` (Sunday).
    pub default_week_day: Weekday,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub default_hour: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub base_url: String,
    /// Three color names from [`COLOR_PALETTE`]; the third only dresses a triangular.
    pub team_colors: [String; 3],
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub locale: String,
    /// The core's messages in the club's language.
    pub messages: Messages,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub display_date_format: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub api_port: u16,
    /// The address the server listens on; `0.0.0.0` (every interface) when unset.
    pub listen_address: IpAddr,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub match_token: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub manage_token: String,
    /// Whether the signup page is on; it then has a `signup_token`.
    pub signup_enabled: bool,
    /// The token of the signup link, kept while the page is off.
    pub signup_token: String,
    /// Absolute, or `None` when unset.
    pub icons_dir: Option<PathBuf>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub meetup_capacity: u32,
    /// The folder holding `config.toml`, which runs the plugins.
    pub workspace: PathBuf,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub data_dir: PathBuf,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub plugins: Vec<Plugin>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub alerts: Option<Alerts>,
}

/// A plugin declared under `[pyball.plugins.<name>]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Plugin {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub name: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub command: Vec<String>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub scopes: BTreeSet<String>,
    /// `false` when the plugin is turned off: declared, but not started.
    pub enabled: bool,
}

/// The Telegram chat alerts go to, from `[pyball.alerts.telegram]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Alerts {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub bot_token: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub chat_id: i64,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub message_thread_id: Option<i64>,
    /// The Bot API the alerts are sent to, with no trailing slash.
    pub api_url: String,
}

/// The Bot API alerts go to unless `[pyball.alerts.telegram]` sets `api_url`.
pub const TELEGRAM_API_URL: &str = "https://api.telegram.org";

/// Why `config.toml` was refused.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Load `path`, with overrides from the process environment.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        Self::load_with_env(path, &|key| std::env::var(key).ok())
    }

    /// Load `path`, reading the `PYBALL_*` overrides through `env`.
    pub fn load_with_env(
        path: &Path,
        env: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|_| {
            error(format!(
                "Configuration file not found: '{}'. {SETUP_HINT}",
                path.display()
            ))
        })?;
        Self::from_text(path, &text, env)
    }

    /// Read `text` as the `config.toml` at `path`, reading the `PYBALL_*` overrides through
    /// `env`; nothing is read from or written to `path` itself.
    pub fn from_text(
        path: &Path,
        text: &str,
        env: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self, ConfigError> {
        let root: Table = text
            .parse()
            .map_err(|e| error(format!("config.toml is not valid TOML: {e}")))?;
        let pyball = root.get("pyball").and_then(Value::as_table);
        let section = |name: &str| {
            pyball
                .and_then(|p| p.get(name))
                .and_then(Value::as_table)
                .cloned()
                .unwrap_or_default()
        };
        let core = section("core");
        let raw = |key: &str| override_or(env, "core", key, core.get(key).cloned());

        let mut missing: Vec<String> = CORE_KEYS
            .iter()
            .filter(|key| {
                let optional = matches!(
                    **key,
                    "listen_address"
                        | "match_token"
                        | "manage_token"
                        | "signup_enabled"
                        | "signup_token"
                        | "icons_dir"
                        | "meetup_capacity"
                );
                !optional && raw(key).is_none()
            })
            .map(|key| format!("core.{key}"))
            .collect();
        for key in ["location", "name"] {
            if raw(key).is_some_and(|v| v.as_str() == Some("")) {
                missing.push(format!("core.{key} (is empty)"));
            }
        }
        if !missing.is_empty() {
            return Err(error(format!(
                "Missing required parameters: {}. {SETUP_HINT}",
                missing.join(", ")
            )));
        }

        let text_of = |key: &str, default: &str| -> Result<String, ConfigError> {
            match raw(key) {
                None => Ok(default.to_owned()),
                Some(Value::String(s)) => Ok(s),
                Some(Value::Integer(i)) => Ok(i.to_string()),
                // The value may be a token, so it stays out of the message.
                Some(_) => Err(error(format!("core.{key} must be text."))),
            }
        };
        let base_url = text_of("base_url", "")?;
        let match_token = text_of("match_token", "")?;
        let manage_token = text_of("manage_token", "")?;
        let signup_token = text_of("signup_token", "")?;
        let signup_enabled = signup_enabled(raw("signup_enabled"))?;
        check_tokens(&match_token, &manage_token, &signup_token, signup_enabled)?;
        let listen_address = text_of("listen_address", "0.0.0.0")?
            .trim()
            .parse::<IpAddr>()
            .map_err(|_| {
                error(format!(
                    "core.listen_address must be an IP address, got: {}.",
                    text_of("listen_address", "").unwrap_or_default()
                ))
            })?;
        let workspace = workspace_of(path);
        let icons_dir = text_of("icons_dir", "")?;
        let locale = text_of("locale", "")?;
        let data_dir = workspace.join(text_of("data_dir", "")?);
        Ok(Config {
            location: text_of("location", "")?,
            name: text_of("name", "")?,
            default_week_day: week_day(&raw("default_week_day").unwrap())?,
            default_hour: text_of("default_hour", "")?,
            base_url,
            team_colors: team_colors(&raw("team_colors").unwrap())?,
            messages: Messages::load(&locale, &data_dir.join("lang/core")),
            locale,
            display_date_format: text_of("display_date_format", "")?,
            api_port: integer(&raw("api_port").unwrap())
                .and_then(|port| u16::try_from(port).ok())
                .unwrap_or(8000),
            listen_address,
            match_token,
            manage_token,
            signup_enabled,
            signup_token,
            icons_dir: (!icons_dir.is_empty()).then(|| workspace.join(icons_dir)),
            meetup_capacity: meetup_capacity(raw("meetup_capacity"))?,
            data_dir,
            plugins: plugins(&section("plugins"))?,
            alerts: alerts(&section("alerts"), env)?,
            workspace,
        })
    }

    /// The base URL plugins reach the API on: loopback when the server listens on every
    /// interface, the listen address itself otherwise.
    pub fn plugin_api_url(&self) -> String {
        let host = if self.listen_address.is_unspecified() {
            if self.listen_address.is_ipv4() {
                "127.0.0.1".into()
            } else {
                "[::1]".into()
            }
        } else if self.listen_address.is_ipv6() {
            format!("[{}]", self.listen_address)
        } else {
            self.listen_address.to_string()
        };
        format!("http://{host}:{}/api/v1", self.api_port)
    }

    /// The emoji of each team color.
    pub fn team_emojis(&self) -> [&'static str; 3] {
        self.team_colors.each_ref().map(|c| palette(c).3)
    }

    /// The background and text hex colors of each team color.
    pub fn team_hex(&self) -> [(&'static str, &'static str); 3] {
        self.team_colors.each_ref().map(|c| {
            let (_, background, text, _) = palette(c);
            (background, text)
        })
    }
}

/// The folder holding `path`, absolute: the current one for a bare `config.toml`.
fn workspace_of(path: &Path) -> PathBuf {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or(Path::new("."));
    // Not `canonicalize`: its `\\?\` paths on Windows take no `./` or `/` after them.
    std::path::absolute(parent).unwrap_or_else(|_| parent.to_owned())
}

/// The [`COLOR_PALETTE`] entry of `color`.
fn palette(color: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    *COLOR_PALETTE
        .iter()
        .find(|(name, ..)| *name == color)
        .expect("team colors are validated at load")
}

/// `value` from `PYBALL_<SECTION>_<KEY>` when set, as a string.
fn override_or(
    env: &dyn Fn(&str) -> Option<String>,
    section: &str,
    key: &str,
    value: Option<Value>,
) -> Option<Value> {
    env(&env_name(section, key)).map(Value::String).or(value)
}

/// The variable that overrides `key` of `section`: `PYBALL_<SECTION>_<KEY>`.
pub fn env_name(section: &str, key: &str) -> String {
    format!(
        "PYBALL_{}_{}",
        section.to_uppercase().replace('.', "_"),
        key.to_uppercase()
    )
}

/// An integer from TOML, or from the text an env override gives.
fn integer(value: &Value) -> Option<i64> {
    match value {
        Value::Integer(i) => Some(*i),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// The three team colors of `value`, a list or a comma-separated text.
fn team_colors(value: &Value) -> Result<[String; 3], ConfigError> {
    let names: Vec<String> = match value {
        Value::String(s) => s.split(',').map(str::trim).map(str::to_lowercase).collect(),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::String(s) => s.trim().to_lowercase(),
                other => other.to_string().trim().to_lowercase(),
            })
            .collect(),
        other => {
            return Err(error(format!(
                "team_colors must be a list of 2 or 3 colors, got: {other}."
            )));
        }
    };
    let names: Vec<String> = names.into_iter().filter(|n| !n.is_empty()).collect();
    if !(2..=3).contains(&names.len()) {
        return Err(error(format!(
            "team_colors debe tener 2 o 3 colores, se encontraron {}: {names:?}.",
            names.len()
        )));
    }
    if let Some(unknown) = names
        .iter()
        .find(|n| !COLOR_PALETTE.iter().any(|c| c.0 == *n))
    {
        let valid: Vec<&str> = COLOR_PALETTE.iter().map(|c| c.0).collect();
        return Err(error(format!(
            "Color de equipo desconocido: '{unknown}'. Opciones: {}",
            valid.join(", ")
        )));
    }
    let third = match names.get(2) {
        Some(third) => third.clone(),
        None => COLOR_PALETTE
            .iter()
            .map(|c| c.0)
            .find(|c| !names.iter().any(|n| n == c))
            .unwrap()
            .to_owned(),
    };
    Ok([names[0].clone(), names[1].clone(), third])
}

/// `default_week_day`: `1` (Monday) to `7` (Sunday).
fn week_day(value: &Value) -> Result<Weekday, ConfigError> {
    integer(value)
        .filter(|n| (1..=7).contains(n))
        .and_then(|n| Weekday::try_from(u8::try_from(n - 1).ok()?).ok())
        .ok_or_else(|| {
            error(format!(
                "default_week_day must be a number from 1 (Monday) to 7 (Sunday), got: \
                 {value}."
            ))
        })
}

/// `meetup_capacity`, 10 when unset.
fn meetup_capacity(value: Option<Value>) -> Result<u32, ConfigError> {
    let Some(value) = value else { return Ok(10) };
    let capacity = integer(&value)
        .ok_or_else(|| error(format!("meetup_capacity must be an integer, got: {value}.")))?;
    if capacity < 2 {
        return Err(error(format!(
            "meetup_capacity must be at least 2, got: {capacity}."
        )));
    }
    u32::try_from(capacity).map_err(|_| error(format!("meetup_capacity is too large: {capacity}.")))
}

/// `signup_enabled`, `false` when unset.
fn signup_enabled(value: Option<Value>) -> Result<bool, ConfigError> {
    match &value {
        None => Ok(false),
        Some(Value::Boolean(on)) => Ok(*on),
        Some(Value::String(s)) if s.trim() == "true" => Ok(true),
        Some(Value::String(s)) if s.trim() == "false" => Ok(false),
        Some(other) => Err(error(format!(
            "core.signup_enabled must be true or false, got: {other}."
        ))),
    }
}

/// Check the tokens are set, long enough, made of characters that a link and a cookie carry
/// as they are, and all different, since each opens what the others must not. The error lists
/// every problem by key, never a value. `signup_token` may be empty while its page is off.
fn check_tokens(
    match_token: &str,
    manage_token: &str,
    signup_token: &str,
    signup_enabled: bool,
) -> Result<(), ConfigError> {
    let tokens = [
        ("match_token", match_token, MIN_MATCH_TOKEN),
        ("manage_token", manage_token, MIN_TOKEN),
        ("signup_token", signup_token, MIN_TOKEN),
    ];
    let mut problems = Vec::new();
    for (i, (key, token, min)) in tokens.into_iter().enumerate() {
        if token.is_empty() {
            if key != "signup_token" {
                problems.push(format!("core.{key} is missing"));
            } else if signup_enabled {
                problems.push(format!(
                    "core.{key} is missing and core.signup_enabled is true"
                ));
            }
            continue;
        }
        if token.chars().count() < min {
            problems.push(format!("core.{key} must have {min} characters or more"));
        }
        if !token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c))
        {
            problems.push(format!(
                "core.{key} may only have unaccented letters, digits and - . _ ~"
            ));
        }
        for (other, _, _) in tokens[..i].iter().filter(|(_, t, _)| *t == token) {
            problems.push(format!("core.{other} and core.{key} must be different"));
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(error(format!(
        "Access tokens: {}. Make each one with uuidgen. {SETUP_HINT}",
        problems.join("; ")
    )))
}

/// The plugins declared in the `[pyball.plugins]` section.
fn plugins(section: &Table) -> Result<Vec<Plugin>, ConfigError> {
    section
        .iter()
        .map(|(name, table)| {
            let command: Option<Vec<String>> = table
                .get("command")
                .and_then(Value::as_array)
                .and_then(|parts| {
                    parts
                        .iter()
                        .map(|p| p.as_str().filter(|s| !s.is_empty()).map(str::to_owned))
                        .collect()
                })
                .filter(|parts: &Vec<String>| !parts.is_empty());
            let Some(command) = command else {
                return Err(error(format!(
                    "plugins.{name}.command must be a non-empty list of strings, \
                     e.g. [\"./plugins/my-plugin\", \"--verbose\"]."
                )));
            };
            let raw_scopes = table.get("scopes").cloned().unwrap_or(Value::Array(vec![]));
            let scopes: Option<BTreeSet<String>> = raw_scopes.as_array().and_then(|items| {
                items
                    .iter()
                    .map(|s| {
                        s.as_str()
                            .filter(|s| PLUGIN_SCOPES.contains(s))
                            .map(str::to_owned)
                    })
                    .collect()
            });
            let Some(scopes) = scopes else {
                return Err(error(format!(
                    "plugins.{name}.scopes only accepts {}; got: {raw_scopes}.",
                    PLUGIN_SCOPES.join(", ")
                )));
            };
            let Some(enabled) = table.get("enabled").map_or(Some(true), Value::as_bool) else {
                return Err(error(format!(
                    "plugins.{name}.enabled must be true or false."
                )));
            };
            Ok(Plugin {
                name: name.clone(),
                command,
                scopes,
                enabled,
            })
        })
        .collect()
}

/// `[pyball.alerts.telegram]`: `None` (alerts off) when `chat_id` is missing or 0.
fn alerts(
    section: &Table,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<Alerts>, ConfigError> {
    let path = "alerts.telegram";
    let telegram = section
        .get("telegram")
        .and_then(Value::as_table)
        .cloned()
        .unwrap_or_default();
    let raw = |key: &str| override_or(env, path, key, telegram.get(key).cloned());
    let blank = |v: &Option<Value>| match v {
        None => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Integer(i)) => *i == 0,
        Some(_) => false,
    };
    let (chat, thread) = (raw("chat_id"), raw("message_thread_id"));
    let shown = |v: &Option<Value>| v.as_ref().map_or("None".to_owned(), Value::to_string);
    let invalid = || {
        error(format!(
            "{path}.chat_id and {path}.message_thread_id must be integers, \
             got: {}, {}.",
            shown(&chat),
            shown(&thread)
        ))
    };
    let chat_id = if blank(&chat) {
        0
    } else {
        chat.as_ref().and_then(integer).ok_or_else(invalid)?
    };
    let thread_id = if blank(&thread) {
        None
    } else {
        Some(thread.as_ref().and_then(integer).ok_or_else(invalid)?)
    };
    if chat_id == 0 {
        return Ok(None);
    }
    let bot_token = match raw("bot_token") {
        Some(Value::String(s)) if !s.is_empty() => s,
        _ => {
            return Err(error(format!(
                "{path}.bot_token is missing: it is needed to send the alerts."
            )));
        }
    };
    let api_url = match raw("api_url") {
        Some(Value::String(s)) if !s.trim_end_matches('/').is_empty() => {
            s.trim_end_matches('/').to_owned()
        }
        _ => TELEGRAM_API_URL.to_owned(),
    };
    Ok(Some(Alerts {
        bot_token,
        chat_id,
        message_thread_id: thread_id.filter(|t| *t != 0),
        api_url,
    }))
}

/// A config error with `message`.
fn error(message: String) -> ConfigError {
    ConfigError(message)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn a_plugin_keeps_its_command_scopes_and_tokens_out_of_the_editable_keys() {
        for key in ["command", "scopes", "bot_token", "token"] {
            assert!(!plugin_key_editable(key), "{key}");
        }
        assert!(plugin_key_editable("chat_id"));
    }

    /// The config the contract suite writes, for other modules' tests.
    pub(crate) fn sample_config() -> Config {
        load(FULL, &[]).unwrap()
    }

    /// The `manage_token` of [`FULL`], of the minimum length.
    const MANAGE: &str = "manage-0123456789-0123456789-012";
    /// A `signup_token` of the minimum length.
    const SIGNUP: &str = "signup-0123456789-0123456789-012";

    const FULL: &str = r#"[pyball.core]
location = "Campo"
name = "Contrato"
default_week_day = 3
default_hour = "20:00"
base_url = "http://localhost"
team_colors = ["white", "black", "red"]
locale = "C.UTF-8"
display_date_format = "%Y-%m-%d %H:%M"
data_dir = "data"
api_port = 8123
match_token = "scoreboard"
manage_token = "manage-0123456789-0123456789-012"
"#;

    fn load(text: &str, env: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, text).unwrap();
        let env: HashMap<String, String> = env
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::load_with_env(&path, &|key| env.get(key).cloned())
    }

    fn message(text: &str, env: &[(&str, &str)]) -> String {
        load(text, env).unwrap_err().0
    }

    #[test]
    fn the_contract_suite_config_loads_with_the_defaults() {
        let config = load(FULL, &[]).unwrap();
        assert_eq!(config.location, "Campo");
        assert_eq!(config.api_port, 8123);
        assert_eq!(config.manage_token, MANAGE);
        assert_eq!(config.match_token, "scoreboard");
        assert_eq!(config.icons_dir, None);
        assert_eq!(config.meetup_capacity, 10);
        assert_eq!(config.default_week_day, Weekday::Wed);
        assert_eq!(config.plugins, []);
        assert_eq!(config.alerts, None);
        assert_eq!(config.data_dir, config.workspace.join("data"));
    }

    #[test]
    fn the_sample_template_loads() {
        let config = load(
            include_str!("../../templates/config.toml"),
            &[
                ("PYBALL_CORE_MATCH_TOKEN", "scoreboard"),
                ("PYBALL_CORE_MANAGE_TOKEN", MANAGE),
            ],
        )
        .unwrap();
        assert_eq!(config.location, "Parque Central");
        assert_eq!(config.alerts, None);
    }

    #[test]
    fn a_missing_file_points_to_the_setup_guide() {
        let error = Config::load(Path::new("/nonexistent/config.toml")).unwrap_err();
        assert!(error.0.starts_with("Configuration file not found"));
        assert!(error.0.ends_with(SETUP_HINT));
    }

    #[test]
    fn a_bare_file_name_lives_in_the_current_folder() {
        assert_eq!(
            workspace_of(Path::new("config.toml")),
            std::env::current_dir().unwrap()
        );
    }

    #[test]
    fn missing_and_empty_keys_are_listed() {
        let text = FULL
            .replace("location = \"Campo\"", "location = \"\"")
            .replace("locale = \"C.UTF-8\"\n", "");
        assert_eq!(
            message(&text, &[]),
            "Missing required parameters: core.locale, core.location (is empty). \
             See the setup guide: https://github.com/lulivi/pyball/blob/main/docs/setup.md"
        );
    }

    /// The error of [`FULL`] with `key` set to `value`, the same from the file and from the
    /// environment, or `None` when both load; the page is on with `signup` only.
    fn token_error(key: &str, value: &str, signup: bool) -> Option<String> {
        let kept: String = FULL
            .lines()
            .filter(|line| !line.starts_with(key))
            .map(|line| format!("{line}\n"))
            .collect();
        let base = format!("{kept}signup_enabled = {signup}\n");
        let by_file = load(&format!("{base}{key} = \"{value}\"\n"), &[]);
        let variable = format!("PYBALL_CORE_{}", key.to_uppercase());
        let by_env = load(&base, &[(&variable, value)]);
        let [by_file, by_env] = [by_file, by_env].map(|loaded| loaded.err().map(|e| e.0));
        assert_eq!(by_file, by_env, "{key}");
        by_file
    }

    #[test]
    fn each_token_has_a_minimum_length_and_usable_characters() {
        for (key, min) in [
            ("match_token", 8),
            ("manage_token", 32),
            ("signup_token", 32),
        ] {
            let error = |value: &str| token_error(key, value, key == "signup_token");
            assert_eq!(error(&"a".repeat(min)), None, "{key}");
            assert_eq!(error(&"a".repeat(500)), None, "{key}");
            let missing = error("").unwrap();
            assert!(
                missing.contains(&format!("core.{key} is missing")),
                "{missing}"
            );
            assert!(missing.contains("uuidgen"), "{missing}");
            let short = error(&"a".repeat(min - 1)).unwrap();
            let wanted = format!("core.{key} must have {min} characters or more");
            assert!(short.contains(&wanted), "{short}");
            for unusable in [" ", "ñ", "&", "#", "+", "%", ";"] {
                let refused = error(&unusable.repeat(min)).unwrap();
                assert!(
                    refused.contains(&format!("core.{key} may only")),
                    "{refused}"
                );
            }
        }
        for uuid in [
            "3f2b8c1e-6d4a-4f0b-9a57-0c1d2e3f4a5b",
            "3f2b8c1e6d4a4f0b9a570c1d2e3f4a5b",
        ] {
            assert_eq!(token_error("manage_token", uuid, false), None);
        }
    }

    #[test]
    fn an_absent_page_token_is_missing_whatever_the_base_url() {
        for scheme in ["http", "https"] {
            let text = FULL.replace("http://", &format!("{scheme}://"));
            for key in ["match_token", "manage_token"] {
                let absent: Vec<&str> = text.lines().filter(|l| !l.starts_with(key)).collect();
                let refused = message(&absent.join("\n"), &[]);
                assert!(
                    refused.contains(&format!("core.{key} is missing")),
                    "{refused}"
                );
            }
        }
    }

    #[test]
    fn two_equal_tokens_are_refused_by_name() {
        let same = |key: &str, value: &str, other: &str| {
            let refused = token_error(key, value, false).unwrap();
            let wanted = format!("core.{other} must be different");
            assert!(refused.contains(&wanted), "{refused}");
            assert!(!refused.contains(value), "{refused}");
        };
        same("match_token", MANAGE, "match_token and core.manage_token");
        same("signup_token", MANAGE, "manage_token and core.signup_token");
        let long = FULL.replace("scoreboard", SIGNUP);
        let refused = message(&long, &[("PYBALL_CORE_SIGNUP_TOKEN", SIGNUP)]);
        let wanted = "core.match_token and core.signup_token must be different";
        assert!(refused.contains(wanted), "{refused}");
    }

    #[test]
    fn every_token_problem_is_listed_at_once_without_the_values() {
        let text = FULL.replace(MANAGE, "hunter2").replace("scoreboard", "");
        assert_eq!(
            message(&text, &[]),
            "Access tokens: core.match_token is missing; \
             core.manage_token must have 32 characters or more. Make each one with uuidgen. \
             See the setup guide: https://github.com/lulivi/pyball/blob/main/docs/setup.md"
        );
        let number = message(&FULL.replace("\"scoreboard\"", "1234.5678"), &[]);
        assert_eq!(number, "core.match_token must be text.");
    }

    #[test]
    fn the_signup_page_is_off_by_default_and_needs_its_token_only_when_on() {
        let config = load(FULL, &[]).unwrap();
        assert_eq!(
            (config.signup_enabled, config.signup_token.as_str()),
            (false, "")
        );
        let on = format!("{FULL}signup_enabled = true\nsignup_token = \"{SIGNUP}\"\n");
        let config = load(&on, &[]).unwrap();
        assert_eq!(
            (config.signup_enabled, config.signup_token.as_str()),
            (true, SIGNUP)
        );
        let off = load(&on, &[("PYBALL_CORE_SIGNUP_ENABLED", "false")]).unwrap();
        assert_eq!(
            (off.signup_enabled, off.signup_token.as_str()),
            (false, SIGNUP)
        );
        assert_eq!(token_error("signup_token", "", false), None);
        let short = token_error("signup_token", "short", false).unwrap();
        assert!(short.contains("core.signup_token must have 32"), "{short}");
        let wordy = message(&on.replace("= true", "= \"sí\""), &[]);
        assert!(wordy.contains("must be true or false"), "{wordy}");
    }

    #[test]
    fn env_vars_override_the_file() {
        let config = load(
            FULL,
            &[
                ("PYBALL_CORE_LOCATION", "Pista"),
                ("PYBALL_CORE_TEAM_COLORS", "Yellow, black"),
                ("PYBALL_CORE_MEETUP_CAPACITY", "12"),
                ("PYBALL_CORE_API_PORT", "9000"),
                ("PYBALL_CORE_MATCH_TOKEN", "from-env"),
                ("PYBALL_CORE_DEFAULT_WEEK_DAY", "7"),
            ],
        )
        .unwrap();
        assert_eq!(config.location, "Pista");
        assert_eq!(config.team_colors, ["yellow", "black", "white"]);
        assert_eq!(config.meetup_capacity, 12);
        assert_eq!(config.api_port, 9000);
        assert_eq!(config.match_token, "from-env");
        assert_eq!(config.default_week_day, Weekday::Sun);
    }

    #[test]
    fn an_env_var_fills_a_key_the_file_lacks() {
        let text = FULL.replace("location = \"Campo\"\n", "");
        let config = load(&text, &[("PYBALL_CORE_LOCATION", "Pista")]).unwrap();
        assert_eq!(config.location, "Pista");
    }

    #[test]
    fn listen_address_defaults_to_every_interface_and_takes_file_and_env() {
        assert_eq!(
            load(FULL, &[]).unwrap().listen_address.to_string(),
            "0.0.0.0"
        );
        let text = FULL.replace(
            "api_port = 8123",
            "api_port = 8123\nlisten_address = \"::1\"",
        );
        assert_eq!(load(&text, &[]).unwrap().listen_address.to_string(), "::1");
        let config = load(&text, &[("PYBALL_CORE_LISTEN_ADDRESS", "127.0.0.1")]).unwrap();
        assert_eq!(config.listen_address.to_string(), "127.0.0.1");
        assert_eq!(config.plugin_api_url(), "http://127.0.0.1:8123/api/v1");
        let v6 = load(&text, &[]).unwrap();
        assert_eq!(v6.plugin_api_url(), "http://[::1]:8123/api/v1");
        let any = load(FULL, &[("PYBALL_CORE_LISTEN_ADDRESS", "::")]).unwrap();
        assert_eq!(any.plugin_api_url(), "http://[::1]:8123/api/v1");
    }

    #[test]
    fn a_listen_address_that_is_not_an_ip_is_refused() {
        let err = load(FULL, &[("PYBALL_CORE_LISTEN_ADDRESS", "localhost")]).unwrap_err();
        assert!(
            err.to_string()
                .contains("core.listen_address must be an IP address"),
            "{err}"
        );
    }

    #[test]
    fn an_unreadable_port_falls_back_to_8000() {
        let config = load(FULL, &[("PYBALL_CORE_API_PORT", "http")]).unwrap();
        assert_eq!(config.api_port, 8000);
    }

    #[test]
    fn two_colors_get_the_first_free_third() {
        let text = FULL.replace(r#"["white", "black", "red"]"#, r#"["white", "black"]"#);
        let config = load(&text, &[]).unwrap();
        assert_eq!(config.team_colors, ["white", "black", "red"]);
        assert_eq!(config.team_emojis(), ["⚪", "⚫", "🔴"]);
    }

    #[test]
    fn bad_team_colors_are_refused() {
        let one = FULL.replace(r#"["white", "black", "red"]"#, r#"["white"]"#);
        assert!(message(&one, &[]).starts_with("team_colors debe tener 2 o 3 colores"));
        let unknown = FULL.replace("\"red\"]", "\"rosa\"]");
        assert!(message(&unknown, &[]).starts_with("Color de equipo desconocido: 'rosa'"));
        let scalar = FULL.replace(r#"["white", "black", "red"]"#, "3");
        assert!(message(&scalar, &[]).starts_with("team_colors must be a list"));
    }

    #[test]
    fn the_week_day_is_a_number_from_one_to_seven() {
        let monday = load(
            &FULL.replace("default_week_day = 3", "default_week_day = 1"),
            &[],
        );
        assert_eq!(monday.unwrap().default_week_day, Weekday::Mon);
        for value in ["0", "8", "wednesday"] {
            let error = message(FULL, &[("PYBALL_CORE_DEFAULT_WEEK_DAY", value)]);
            assert!(
                error.starts_with("default_week_day must be"),
                "{value}: {error}"
            );
        }
    }

    #[test]
    fn a_capacity_must_be_an_integer_of_at_least_two() {
        for value in ["1", "diez", "0"] {
            let error = message(FULL, &[("PYBALL_CORE_MEETUP_CAPACITY", value)]);
            assert!(
                error.starts_with("meetup_capacity must be"),
                "{value}: {error}"
            );
        }
    }

    #[test]
    fn relative_paths_follow_the_config_file_and_absolute_ones_stay() {
        let text = FULL.replace("[pyball.core]", "[pyball.core]\nicons_dir = \"icons\"");
        let config = load(&text, &[]).unwrap();
        assert_eq!(config.icons_dir, Some(config.workspace.join("icons")));
        let absolute = if cfg!(windows) {
            "C:/srv/club"
        } else {
            "/srv/club"
        };
        let text = FULL.replace("data_dir = \"data\"", &format!("data_dir = \"{absolute}\""));
        assert_eq!(load(&text, &[]).unwrap().data_dir, Path::new(absolute));
    }

    #[test]
    fn removed_keys_are_ignored() {
        let text = format!("{FULL}gone = \"x\"\n[pyball.signup]\nenabled = true\n");
        assert!(load(&text, &[]).is_ok());
    }

    #[test]
    fn a_plugin_table_gives_its_command_and_scopes() {
        let text = format!(
            "{FULL}[pyball.plugins.example]\ncommand = [\"./plugins/example\", \"-v\"]\n\
             scopes = [\"players:read\", \"meetups:write\"]\n"
        );
        let config = load(&text, &[]).unwrap();
        assert_eq!(
            config.plugins,
            [Plugin {
                name: "example".into(),
                command: vec!["./plugins/example".into(), "-v".into()],
                scopes: ["meetups:write".into(), "players:read".into()].into(),
                enabled: true,
            }]
        );
    }

    #[test]
    fn a_plugin_can_be_turned_off() {
        let text =
            format!("{FULL}[pyball.plugins.example]\ncommand = [\"./x\"]\nenabled = false\n");
        assert!(!load(&text, &[]).unwrap().plugins[0].enabled);
    }

    #[test]
    fn a_bad_plugin_table_is_refused() {
        for (table, field) in [
            ("command = []", "command"),
            ("command = \"./x\"", "command"),
            ("command = [\"./x\"]\nscopes = [\"admin\"]", "scopes"),
            ("command = [\"./x\"]\nenabled = \"no\"", "enabled"),
        ] {
            let text = format!("{FULL}[pyball.plugins.bad]\n{table}\n");
            assert!(
                message(&text, &[]).starts_with(&format!("plugins.bad.{field}")),
                "{table}"
            );
        }
    }

    #[test]
    fn alerts_turn_on_with_a_chat_and_need_a_token() {
        let section = "[pyball.alerts.telegram]\nbot_token = \"t\"\nchat_id = -100\n\
                       message_thread_id = \"\"\n";
        let config = load(&format!("{FULL}{section}"), &[]).unwrap();
        assert_eq!(
            config.alerts,
            Some(Alerts {
                bot_token: "t".into(),
                chat_id: -100,
                message_thread_id: None,
                api_url: TELEGRAM_API_URL.into(),
            })
        );
        let env = [
            ("PYBALL_ALERTS_TELEGRAM_CHAT_ID", "-200"),
            ("PYBALL_ALERTS_TELEGRAM_MESSAGE_THREAD_ID", "7"),
            ("PYBALL_ALERTS_TELEGRAM_API_URL", "http://env:1"),
        ];
        let alerts = load(&format!("{FULL}{section}"), &env)
            .unwrap()
            .alerts
            .unwrap();
        assert_eq!((alerts.chat_id, alerts.message_thread_id), (-200, Some(7)));
        assert_eq!(alerts.api_url, "http://env:1");
        let own_api = format!("{FULL}{section}api_url = \"http://bot-api:8081/\"\n");
        let alerts = load(&own_api, &[]).unwrap().alerts.unwrap();
        assert_eq!(alerts.api_url, "http://bot-api:8081");
        let tokenless = "[pyball.alerts.telegram]\nchat_id = 5\n";
        assert_eq!(
            message(&format!("{FULL}{tokenless}"), &[]),
            "alerts.telegram.bot_token is missing: it is needed to send the alerts."
        );
        let wordy = "[pyball.alerts.telegram]\nchat_id = \"grupo\"\n";
        assert!(message(&format!("{FULL}{wordy}"), &[]).contains("must be integers"));
    }

    #[test]
    fn alerts_are_off_without_a_chat() {
        let section = "[pyball.alerts.telegram]\nbot_token = \"\"\nchat_id = 0\n";
        assert_eq!(load(&format!("{FULL}{section}"), &[]).unwrap().alerts, None);
    }
}
