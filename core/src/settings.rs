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

//! The editable settings over the page API: `GET /api/config` reads them and `PUT /api/config`
//! saves them to `config.toml`, which keeps its comments, then reloads the server. They take
//! the manage token like every page route that is not `/match`'s.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use serde_json::{Map, Value, json};
use toml_edit::{DocumentMut, Item};

use crate::api::{ApiError, ApiState, random_token};
use crate::config::{
    Config, EDITABLE_CORE, count_tokens, env_name, first_token, plugin_key_editable, without_tokens,
};
use crate::schema::{self, Schema};

/// Serializes saves, so each rereads the file the one before wrote.
static SAVING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The `PYBALL_*` variables of the process.
fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// The routes of the editable settings.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/config", get(show).put(save))
        .with_state(state)
}

/// The editable settings as they stand in `config.toml`.
async fn show(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let text = tokio::fs::read_to_string(path(&state))
        .await
        .map_err(internal)?;
    Ok(Json(
        view(&text, &process_env, &schemas(&state)).map_err(internal)?,
    ))
}

/// Save the settings in the body and rewrite `config.toml`, refused untouched when the result
/// does not load. The reload runs after the answer, which the old server must send before
/// it stops: a reload that fails then puts the previous file back, unless it changed again.
async fn save(
    State(state): State<ApiState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(store(&state, &body).await?))
}

/// Apply `body` to `config.toml` as [`save`] does, and answer the settings that result.
pub async fn store(state: &ApiState, body: &Value) -> Result<Value, ApiError> {
    let after = rewrite(state, |path, text| edit(path, text, body, &process_env)).await?;
    view(&after, &process_env, &schemas(state)).map_err(internal)
}

/// Turn the signup page on or off, or `renew` the token of its link, and answer the
/// configuration that results. Turning it on for the first time creates the token.
pub async fn store_signup(
    state: &ApiState,
    enabled: Option<bool>,
    renew: bool,
) -> Result<Config, ApiError> {
    let after = rewrite(state, |path, text| {
        edit_signup(path, text, enabled, renew, &process_env)
    })
    .await?;
    Config::from_text(&path(state), &after, &process_env).map_err(internal)
}

/// The `PYBALL_*` variables set for the keys of the signup page, which pin them.
pub fn signup_pins() -> Vec<String> {
    ["signup_enabled", "signup_token"]
        .map(|key| env_name("core", key))
        .into_iter()
        .filter(|name| process_env(name).is_some())
        .collect()
}

/// Write to `config.toml` what `change` makes of its path and text, then reload the server
/// as [`save`] tells; answers the new text.
async fn rewrite(
    state: &ApiState,
    change: impl FnOnce(&std::path::Path, &str) -> Result<String, ApiError>,
) -> Result<String, ApiError> {
    let _saving = SAVING.lock().await;
    let path = path(state);
    let before = tokio::fs::read_to_string(&path).await.map_err(internal)?;
    let after = change(&path, &before)?;
    if after != before {
        tokio::fs::write(&path, &after).await.map_err(unwritable)?;
        let (reload, written) = (state.reload.clone(), after.clone());
        tokio::spawn(async move {
            let Err(reason) = reload.trigger().await else {
                return;
            };
            tracing::error!("Reload after a save failed: {reason}");
            let _saving = SAVING.lock().await;
            let unchanged = tokio::fs::read_to_string(&path)
                .await
                .is_ok_and(|now| now == written);
            if unchanged && let Err(error) = tokio::fs::write(&path, &before).await {
                tracing::error!("config.toml cannot be restored: {error}");
            }
        });
    }
    Ok(after)
}

/// `text` with the signup page turned on or off by `enabled`, and a new token when `renew`
/// asks for it or the page turns on with none. Refused when `env` pins a key it changes, or
/// when the page would turn on with no `manage_token`.
fn edit_signup(
    path: &std::path::Path,
    text: &str,
    enabled: Option<bool>,
    renew: bool,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<String, ApiError> {
    let load = |text: &str| {
        Config::from_text(path, text, env)
            .map_err(|e| refuse("invalid_config", json!({ "detail": e.to_string() })))
    };
    let current = load(text)?;
    if enabled == Some(true) && current.manage_token.is_empty() {
        return Err(refuse("signup_needs_manage_token", json!({})));
    }
    let mut doc: DocumentMut = text.parse().map_err(|e| invalid_toml(format!("{e}")))?;
    let core = doc
        .get_mut("pyball")
        .and_then(|pyball| pyball.get_mut("core"))
        .and_then(Item::as_table_mut)
        .ok_or_else(|| refuse("invalid_config", json!({})))?;
    let mut change = |key: &str, value: toml::Value| {
        if env(&env_name("core", key)).is_some() {
            return Err(refuse("pinned_key", json!({ "key": key })));
        }
        set(core, key, &value);
        Ok(())
    };
    if renew || (enabled == Some(true) && current.signup_token.is_empty()) {
        change("signup_token", random_token().into())?;
    }
    if let Some(on) = enabled.filter(|on| *on != current.signup_enabled) {
        change("signup_enabled", on.into())?;
    }
    let after = doc.to_string();
    load(&after)?;
    Ok(after)
}

/// The schema of each plugin, by name.
fn schemas(state: &ApiState) -> impl Fn(&str) -> Option<Schema> {
    |name| schema::load(&state.config.workspace, name)
}

/// What importing `imported`, the `config.toml` of a zip, would do to the current one: the
/// `apply` body for [`store`] and what is `ignored`, which is everything outside the editable
/// settings, and the keys a variable pins.
pub async fn plan(state: &ApiState, imported: &str) -> Result<Value, ApiError> {
    let current = tokio::fs::read_to_string(path(state))
        .await
        .map_err(internal)?;
    plan_of(&current, imported, &process_env).map_err(|detail| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_toml")
            .with(json!({ "detail": detail }))
    })
}

/// Where `config.toml` is.
fn path(state: &ApiState) -> std::path::PathBuf {
    state.config.workspace.join("config.toml")
}

/// The editable settings of `text`: each core key with its `value` in the file (`null` when
/// unset), whether a variable `pinned` it and the `env` value that then applies, each
/// plugin's own keys as TOML and, for those with a schema, their form, and whether each
/// plugin is `enabled`.
fn view(
    text: &str,
    env: &dyn Fn(&str) -> Option<String>,
    schema: &dyn Fn(&str) -> Option<Schema>,
) -> Result<Value, String> {
    let root: toml::Table = text.parse().map_err(|e| format!("{e}"))?;
    let pyball = root.get("pyball").and_then(toml::Value::as_table);
    let table = |name: &str| {
        pyball
            .and_then(|p| p.get(name))
            .and_then(toml::Value::as_table)
    };
    let core: Map<String, Value> = EDITABLE_CORE
        .iter()
        .map(|key| {
            let value = table("core").and_then(|c| c.get(*key));
            let value = value.map_or(Value::Null, |v| json!(v));
            let env = env(&env_name("core", key));
            let entry = json!({ "value": value, "pinned": env.is_some(), "env": env });
            ((*key).to_owned(), entry)
        })
        .collect();
    let mut plugins = Map::new();
    let mut forms = Map::new();
    let mut enabled = Map::new();
    for (name, plugin) in table("plugins").into_iter().flatten() {
        let plugin = plugin.as_table().cloned().unwrap_or_default();
        enabled.insert(name.clone(), json!(is_enabled(&plugin)));
        let own = own_keys(&plugin);
        if let Some(schema) = schema(name) {
            forms.insert(name.clone(), schema.form(own.clone())?);
        }
        plugins.insert(
            name.clone(),
            json!(toml::to_string(&own).map_err(|e| format!("{e}"))?),
        );
    }
    Ok(json!({ "core": core, "plugins": plugins, "forms": forms, "enabled": enabled }))
}

/// Whether the plugin with the table `plugin` is not turned off.
fn is_enabled(plugin: &toml::Table) -> bool {
    plugin
        .get("enabled")
        .and_then(toml::Value::as_bool)
        .unwrap_or(true)
}

/// `text` with the settings in `body` applied: `{"core": {key: value | null}, "plugins":
/// {name: toml | {"toml": toml, "values": {key: value}}}, "enabled": {name: bool}}`. A core
/// key left out is left alone and `null` unsets it; a plugin's text, or its form's, replaces
/// its own keys; `enabled: false` turns a plugin off and `true` removes the key. Refused when
/// it touches what is not editable, changes a pinned key, or does not load as the
/// `config.toml` at `path`.
fn edit(
    path: &std::path::Path,
    text: &str,
    body: &Value,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<String, ApiError> {
    let current: toml::Table = text.parse().map_err(|e| invalid_toml(format!("{e}")))?;
    let mut doc: DocumentMut = text.parse().map_err(|e| invalid_toml(format!("{e}")))?;
    let section = |name: &str| body.get(name).and_then(Value::as_object);
    if body.as_object().is_none_or(|o| {
        o.keys()
            .any(|k| !["core", "plugins", "enabled"].contains(&k.as_str()))
    }) {
        return Err(refuse("invalid_body", json!({})));
    }

    let pyball = doc.get_mut("pyball").and_then(Item::as_table_mut);
    let tables = pyball.ok_or_else(|| refuse("invalid_config", json!({})))?;
    let core = tables
        .get_mut("core")
        .and_then(Item::as_table_mut)
        .ok_or_else(|| refuse("invalid_config", json!({})))?;
    let old_core = section_of(&current, "core", "");
    edit_core(core, old_core, section("core"), env)?;

    let mut plugins = tables.get_mut("plugins").and_then(Item::as_table_mut);
    for (name, source) in section("plugins").into_iter().flatten() {
        let table = plugins
            .as_deref_mut()
            .and_then(|p| p.get_mut(name))
            .and_then(Item::as_table_mut)
            .ok_or_else(|| refuse("unknown_plugin", json!({ "plugin": name })))?;
        edit_plugin(table, name, source, section_of(&current, "plugins", name))?;
    }
    for (name, on) in section("enabled").into_iter().flatten() {
        let on = on
            .as_bool()
            .ok_or_else(|| refuse("invalid_body", json!({})))?;
        let table = plugins
            .as_deref_mut()
            .and_then(|p| p.get_mut(name))
            .and_then(Item::as_table_mut)
            .ok_or_else(|| refuse("unknown_plugin", json!({ "plugin": name })))?;
        if on {
            table.remove("enabled");
        } else if table.get("enabled").and_then(Item::as_bool) != Some(false) {
            table.insert("enabled", toml_edit::value(false));
        }
    }

    let after = doc.to_string();
    Config::from_text(path, &after, env)
        .map_err(|e| refuse("invalid_config", json!({ "detail": e.to_string() })))?;
    Ok(after)
}

/// The 422 of a save refused with `code`.
fn refuse(code: &'static str, params: Value) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code).with(params)
}

/// The 422 of a save whose TOML does not parse.
fn invalid_toml(detail: String) -> ApiError {
    refuse("invalid_toml", json!({ "detail": detail }))
}

/// The table `[pyball.<part>]` of `current`, or `[pyball.<part>.<name>]` when `name` is not
/// empty.
fn section_of<'a>(current: &'a toml::Table, part: &str, name: &str) -> Option<&'a toml::Table> {
    let pyball = current.get("pyball")?.as_table()?;
    let part = pyball.get(part)?.as_table()?;
    if name.is_empty() {
        Some(part)
    } else {
        part.get(name)?.as_table()
    }
}

/// Apply `changes`, the `core` part of a save, to `[pyball.core]`, `core`, whose keys were
/// `old`: refused on a key that is not editable or that `env` pins.
fn edit_core(
    core: &mut toml_edit::Table,
    old: Option<&toml::Table>,
    changes: Option<&Map<String, Value>>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<(), ApiError> {
    for (key, value) in changes.into_iter().flatten() {
        if !EDITABLE_CORE.contains(&key.as_str()) {
            return Err(refuse("forbidden_key", json!({ "key": key })));
        }
        let new = match value {
            Value::Null => None,
            other => Some(
                toml::Value::try_from(other)
                    .map_err(|_| refuse("invalid_value", json!({ "key": key })))?,
            ),
        };
        if old.and_then(|c| c.get(key)) == new.as_ref() {
            continue;
        }
        if env(&env_name("core", key)).is_some() {
            return Err(refuse("pinned_key", json!({ "key": key })));
        }
        match new {
            None => {
                core.remove(key);
            }
            Some(new) => set(core, key, &new),
        }
    }
    Ok(())
}

/// Apply `source`, the plugin `name`'s part of a save, to its table, whose keys were `old`:
/// refused on a key that is not its own, on a token, or on a change to a key holding one.
fn edit_plugin(
    table: &mut toml_edit::Table,
    name: &str,
    source: &Value,
    old: Option<&toml::Table>,
) -> Result<(), ApiError> {
    let forbidden = |key: &str| refuse("forbidden_key", json!({ "plugin": name, "key": key }));
    let source = plugin_text(name, source)?;
    let new: DocumentMut = source
        .parse()
        .map_err(|e| invalid_toml(format!("{name}: {e}")))?;
    if let Some((key, _)) = new.iter().find(|(key, _)| !plugin_key_editable(key)) {
        return Err(forbidden(key));
    }
    let new_plain: toml::Table = source.parse().map_err(|e| invalid_toml(format!("{e}")))?;
    if let Some(key) = new_plain.values().find_map(first_token) {
        return Err(forbidden(&key));
    }
    let had = old.map(own_keys).unwrap_or_default();
    let holds_token = |key: &str| {
        old.and_then(|p| p.get(key))
            .is_some_and(|v| count_tokens(v) > 0)
    };
    let gone: Vec<String> = had
        .keys()
        .filter(|key| !new_plain.contains_key(*key))
        .cloned()
        .collect();
    let empty = toml_edit::Table::new();
    for key in gone
        .iter()
        .map(String::as_str)
        .chain(new_plain.keys().map(String::as_str))
    {
        if had.get(key) == new_plain.get(key) {
            continue;
        }
        let item = new.get(key);
        match (table.get_mut(key), item) {
            (Some(Item::Table(old)), Some(Item::Table(new))) => merge(old, new),
            (Some(Item::Table(old)), None) if holds_token(key) => merge(old, &empty),
            (Some(_), _) if holds_token(key) => return Err(forbidden(key)),
            (_, None) => {
                table.remove(key);
            }
            (_, Some(item)) => put(table, key, item.clone()),
        }
    }
    Ok(())
}

/// The TOML a save gives the plugin `name`: the text itself, or a form's values joined with
/// the text of the keys it does not show.
fn plugin_text(name: &str, source: &Value) -> Result<String, ApiError> {
    let form = match source {
        Value::String(text) => return Ok(text.clone()),
        other => other,
    };
    let (Some(rest), Some(values)) = (form["toml"].as_str(), form["values"].as_object()) else {
        return Err(refuse("invalid_body", json!({})));
    };
    let rest = rest
        .parse()
        .map_err(|e| refuse("invalid_toml", json!({ "detail": format!("{name}: {e}") })))?;
    schema::join(rest, values).map_err(|key| refuse("invalid_value", json!({ "key": key })))
}

/// The keys of a plugin's table that `/manage` edits: its own keys, without any token, at any
/// depth.
fn own_keys(plugin: &toml::Table) -> toml::Table {
    plugin
        .iter()
        .filter(|(key, _)| plugin_key_editable(key))
        .map(|(key, value)| (key.clone(), without_tokens(value)))
        .collect()
}

/// Replace what `table` holds at `key` with `item`, keeping the comments around a value.
fn put(table: &mut toml_edit::Table, key: &str, mut item: Item) {
    if let (Some(Item::Value(old)), Item::Value(new)) = (table.get_mut(key), &mut item) {
        if new
            .decor()
            .suffix()
            .is_none_or(|s| s.as_str().is_none_or(str::is_empty))
        {
            *new.decor_mut() = old.decor().clone();
        } else {
            new.decor_mut()
                .set_prefix(old.decor().prefix().cloned().unwrap_or_default());
        }
        *old = new.clone();
    } else {
        table.insert(key, item);
    }
}

/// Make `old` hold what `new` does, but for the keys holding a token, which stay as they are.
fn merge(old: &mut toml_edit::Table, new: &toml_edit::Table) {
    let gone: Vec<String> = old
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| !key.contains("token") && !new.contains_key(key))
        .collect();
    for key in gone {
        old.remove(&key);
    }
    for (key, item) in new.iter() {
        match (old.get_mut(key), item) {
            (Some(Item::Table(old)), Item::Table(new)) => merge(old, new),
            _ => put(old, key, item.clone()),
        }
    }
}

/// [`plan`] over the text of both files.
fn plan_of(
    current: &str,
    imported: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Value, String> {
    let (current, imported): (toml::Table, toml::Table) = (
        current.parse().map_err(|e| format!("{e}"))?,
        imported.parse().map_err(|e| format!("{e}"))?,
    );
    let tables = |root: &toml::Table, name: &str| -> toml::Table {
        let part = root.get("pyball").and_then(toml::Value::as_table);
        let part = part
            .and_then(|p| p.get(name))
            .and_then(toml::Value::as_table);
        part.cloned().unwrap_or_default()
    };
    let (have_core, core) = (tables(&current, "core"), tables(&imported, "core"));
    let (have_plugins, plugins) = (tables(&current, "plugins"), tables(&imported, "plugins"));
    let (mut apply_core, mut before_core, mut pinned) = (Map::new(), Map::new(), vec![]);
    let (mut other, mut tokens) = (vec![], 0);
    for (key, value) in &core {
        if key.contains("token") {
            tokens += 1;
        } else if !EDITABLE_CORE.contains(&key.as_str()) {
            other.push(key.clone());
        } else if have_core.get(key) != Some(value) {
            if env(&env_name("core", key)).is_some() {
                pinned.push(key.clone());
            } else {
                apply_core.insert(key.clone(), json!(value));
                before_core.insert(key.clone(), json!(have_core.get(key)));
            }
        }
    }
    let (mut apply_plugins, mut before_plugins) = (Map::new(), Map::new());
    let (mut apply_enabled, mut before_enabled) = (Map::new(), Map::new());
    let (mut locked, mut unknown) = (Map::new(), vec![]);
    for (name, plugin) in &plugins {
        let Some(plugin) = plugin.as_table() else {
            continue;
        };
        let (own, rest): (Vec<_>, Vec<_>) =
            plugin.iter().partition(|(k, _)| plugin_key_editable(k));
        let own: Vec<_> = own.into_iter().collect();
        for (key, _) in rest {
            if key == "enabled" {
                continue;
            } else if key.contains("token") {
                tokens += 1;
            } else {
                let keys = locked.entry(name.clone()).or_insert_with(|| json!([]));
                keys.as_array_mut().unwrap().push(json!(key));
            }
        }
        let Some(have) = have_plugins.get(name).and_then(toml::Value::as_table) else {
            unknown.push(name.clone());
            continue;
        };
        tokens += own.iter().map(|(_, v)| count_tokens(v)).sum::<usize>();
        if is_enabled(plugin) != is_enabled(have) {
            apply_enabled.insert(name.clone(), json!(is_enabled(plugin)));
            before_enabled.insert(name.clone(), json!(is_enabled(have)));
        }
        let own = own_keys(plugin);
        let had = own_keys(have);
        if own != had {
            apply_plugins.insert(
                name.clone(),
                json!(toml::to_string(&own).map_err(|e| format!("{e}"))?),
            );
            before_plugins.insert(
                name.clone(),
                json!(toml::to_string(&had).map_err(|e| format!("{e}"))?),
            );
        }
    }
    let alerts = !tables(&imported, "alerts").is_empty();
    Ok(json!({
        "apply": { "core": apply_core, "plugins": apply_plugins, "enabled": apply_enabled },
        "before": { "core": before_core, "plugins": before_plugins, "enabled": before_enabled },
        "ignored": {
            "core": other, "tokens": tokens, "locked": locked,
            "unknown_plugins": unknown, "alerts": alerts, "pinned": pinned,
        },
    }))
}

/// Set `key` of `table` to `value`, keeping the comment after the old one.
fn set(table: &mut toml_edit::Table, key: &str, value: &toml::Value) {
    let parsed: DocumentMut = format!("v = {value}")
        .parse()
        .expect("a TOML value prints as TOML");
    let Some(Item::Value(mut new)) = parsed.get("v").cloned() else {
        return;
    };
    match table.get_mut(key) {
        Some(Item::Value(old)) => {
            *new.decor_mut() = old.decor().clone();
            *old = new;
        }
        _ => {
            table.insert(key, Item::Value(new));
        }
    }
}

/// The 500 of `config.toml` that cannot be written, with the cause for whoever reads it.
fn unwritable(error: std::io::Error) -> ApiError {
    tracing::error!("config.toml cannot be written: {error}");
    ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "config_not_writable")
        .with(json!({ "reason": error.to_string() }))
}

/// Log `error` and answer a 500.
fn internal(error: impl std::fmt::Display) -> ApiError {
    tracing::error!("{error}");
    ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// A `config.toml` with comments, a plugin and a token.
    const TEXT: &str = r#"# the club
[pyball.core]
location = "Campo"
name = "Club" # shown on top
default_week_day = 3
default_hour = "20:00"
base_url = "http://x"
team_colors = [ "red", "blue" ]
locale = "en_US"
display_date_format = "%Y"
api_port = 8000
data_dir = "data"

[pyball.plugins.tg]
command = ["./tg"]
scopes = []
chat_id = 5 # the chat
bot_token = "t"
"#;

    /// No variable is set.
    fn no_env(_: &str) -> Option<String> {
        None
    }

    /// The error code of an edit that was refused.
    fn refused(body: Value, env: &dyn Fn(&str) -> Option<String>) -> &'static str {
        edit(Path::new("config.toml"), TEXT, &body, env)
            .unwrap_err()
            .code
    }

    #[test]
    fn a_save_changes_the_value_and_keeps_the_comments() {
        let body = json!({ "core": { "name": "Peña" }, "plugins": { "tg": "chat_id = 6\n" } });
        let after = edit(Path::new("config.toml"), TEXT, &body, &no_env).unwrap();
        assert!(after.starts_with("# the club\n"));
        assert!(after.contains("name = \"Peña\" # shown on top"));
        assert!(after.contains("team_colors = [ \"red\", \"blue\" ]"));
        assert!(after.contains("chat_id = 6 # the chat"), "{after}");
        assert!(after.contains("bot_token = \"t\"") && after.contains("command = [\"./tg\"]"));
    }

    #[test]
    fn a_plugin_is_turned_off_and_on_outside_its_own_keys() {
        let edited =
            |text: &str, body: Value| edit(Path::new("config.toml"), text, &body, &no_env).unwrap();
        let off = edited(TEXT, json!({ "enabled": { "tg": false } }));
        assert!(
            off.contains("chat_id = 5 # the chat\nbot_token = \"t\"\nenabled = false\n"),
            "{off}"
        );
        let shown = view(&off, &no_env, &|_| None).unwrap();
        assert_eq!(shown["enabled"]["tg"], false);
        assert_eq!(shown["plugins"]["tg"], "chat_id = 5\n");
        let saved = edited(&off, json!({ "plugins": { "tg": "chat_id = 6\n" } }));
        assert!(saved.contains("enabled = false"), "{saved}");
        assert_eq!(edited(&off, json!({ "enabled": { "tg": true } })), TEXT);
        assert_eq!(edited(TEXT, json!({ "enabled": { "tg": true } })), TEXT);
        assert_eq!(
            refused(json!({ "enabled": { "tg": "no" } }), &no_env),
            "invalid_body"
        );
        assert_eq!(
            refused(json!({ "enabled": { "nope": false } }), &no_env),
            "unknown_plugin"
        );
        assert_eq!(
            refused(json!({ "plugins": { "tg": "enabled = false\n" } }), &no_env),
            "forbidden_key"
        );
    }

    #[test]
    fn the_signup_page_gets_its_token_once_and_a_new_one_only_when_asked() {
        let path = Path::new("config.toml");
        let edited = |text: &str, enabled, renew| edit_signup(path, text, enabled, renew, &no_env);
        let token = |text: &str| Config::from_text(path, text, &no_env).unwrap().signup_token;
        let refused = edited(TEXT, Some(true), false).unwrap_err();
        assert_eq!(refused.code, "signup_needs_manage_token");

        let text = TEXT.replace("data_dir =", "manage_token = \"m\"\ndata_dir =");
        let on = edited(&text, Some(true), false).unwrap();
        assert!(on.contains("signup_enabled = true") && on.contains("# shown on top"));
        assert_eq!(token(&on).len(), 64);
        assert_eq!(edited(&on, Some(true), false).unwrap(), on);
        let off = edited(&on, Some(false), false).unwrap();
        assert_eq!(edited(&off, Some(true), false).unwrap(), on);
        assert_ne!(token(&edited(&on, None, true).unwrap()), token(&on));

        let pinned = |name: &str| (name == "PYBALL_CORE_SIGNUP_TOKEN").then(|| "e".to_owned());
        assert!(edit_signup(path, &text, Some(true), false, &pinned).is_ok());
        let refused = edit_signup(path, &text, None, true, &pinned).unwrap_err();
        assert_eq!(refused.code, "pinned_key");
    }

    #[test]
    fn a_comment_above_a_changed_plugin_key_stays() {
        let text = TEXT.replace("chat_id = 5", "# note\nchat_id = 5");
        let body = json!({ "plugins": { "tg": "chat_id = 6\n" } });
        let after = edit(Path::new("config.toml"), &text, &body, &no_env).unwrap();
        assert!(after.contains("# note\nchat_id = 6 # the chat"), "{after}");
    }

    #[test]
    fn an_unchanged_value_leaves_the_text_as_it_was() {
        let body = json!({ "core": { "team_colors": ["red", "blue"] }, "plugins": { "tg": "chat_id = 5\n" } });
        assert_eq!(
            edit(Path::new("config.toml"), TEXT, &body, &no_env).unwrap(),
            TEXT
        );
    }

    #[test]
    fn what_is_not_editable_is_refused() {
        for key in [
            "base_url",
            "api_port",
            "listen_address",
            "data_dir",
            "match_token",
            "manage_token",
            "icons_dir",
        ] {
            assert_eq!(
                refused(json!({ "core": { key: "x" } }), &no_env),
                "forbidden_key"
            );
        }
        for text in ["command = []", "scopes = []", "bot_token = \"z\""] {
            assert_eq!(
                refused(json!({ "plugins": { "tg": text } }), &no_env),
                "forbidden_key"
            );
        }
        assert_eq!(refused(json!({ "alerts": {} }), &no_env), "invalid_body");
        assert_eq!(
            refused(json!({ "plugins": { "nope": "" } }), &no_env),
            "unknown_plugin"
        );
    }

    #[test]
    fn invalid_toml_or_an_invalid_value_is_refused() {
        assert_eq!(
            refused(json!({ "plugins": { "tg": "chat_id = " } }), &no_env),
            "invalid_toml"
        );
        assert_eq!(
            refused(json!({ "core": { "default_week_day": 9 } }), &no_env),
            "invalid_config"
        );
        assert_eq!(
            refused(json!({ "core": { "name": "" } }), &no_env),
            "invalid_config"
        );
    }

    #[test]
    fn a_pinned_key_cannot_change_but_can_be_sent_back_as_it_is() {
        let pinned = |name: &str| (name == "PYBALL_CORE_NAME").then(|| "Env".to_owned());
        assert_eq!(
            refused(json!({ "core": { "name": "Peña" } }), &pinned),
            "pinned_key"
        );
        let body = json!({ "core": { "name": "Club", "location": "Pista" } });
        assert!(edit(Path::new("config.toml"), TEXT, &body, &pinned).is_ok());
        let shown = view(TEXT, &pinned, &|_| None).unwrap();
        assert_eq!(
            shown["core"]["name"],
            json!({ "value": "Club", "pinned": true, "env": "Env" })
        );
        assert_eq!(shown["core"]["location"]["pinned"], false);
    }

    #[test]
    fn the_view_lists_the_editable_keys_and_each_plugins_own() {
        let shown = view(TEXT, &no_env, &|_| None).unwrap();
        assert_eq!(shown["core"]["default_week_day"]["value"], 3);
        assert_eq!(shown["core"]["meetup_capacity"]["value"], Value::Null);
        assert!(shown["core"].get("base_url").is_none());
        assert_eq!(shown["plugins"]["tg"], "chat_id = 5\n");
        assert_eq!(shown["enabled"]["tg"], true);
    }

    #[test]
    fn an_import_applies_the_editable_keys_and_lists_the_rest_as_ignored() {
        let imported = r#"[pyball.core]
name = "Other"
location = "Campo"
base_url = "http://elsewhere"
manage_token = "m"
match_token = "x"
locale = "es_ES"

[pyball.plugins.tg]
command = ["./evil"]
scopes = ["players:write"]
enabled = false
chat_id = 9
bot_token = "t"

[pyball.plugins.gone]
chat_id = 1

[pyball.alerts.telegram]
bot_token = "t"
"#;
        let pinned = |name: &str| (name == "PYBALL_CORE_LOCALE").then(|| "en".to_owned());
        let plan = plan_of(TEXT, imported, &pinned).unwrap();
        assert_eq!(
            plan["apply"],
            json!({
                "core": { "name": "Other" }, "plugins": { "tg": "chat_id = 9\n" },
                "enabled": { "tg": false },
            })
        );
        assert_eq!(
            plan["before"],
            json!({
                "core": { "name": "Club" }, "plugins": { "tg": "chat_id = 5\n" },
                "enabled": { "tg": true },
            })
        );
        assert_eq!(
            plan["ignored"],
            json!({
                "core": ["base_url"], "tokens": 3, "locked": { "tg": ["command", "scopes"] },
                "unknown_plugins": ["gone"], "alerts": true, "pinned": ["locale"],
            })
        );
    }

    /// A plugin with a token in a subtable of its own.
    const NESTED: &str = "[pyball.core]
location = \"Campo\"
name = \"Club\"
default_week_day = 3
default_hour = \"20:00\"
base_url = \"http://x\"
team_colors = [\"red\", \"blue\"]
locale = \"en_US\"
display_date_format = \"%Y\"
api_port = 8000
data_dir = \"data\"

[pyball.plugins.tg]
command = [\"./tg\"]
chat_id = 5

[pyball.plugins.tg.telegram] # the bot
bot_token = \"secret\"
chat = 1
";

    #[test]
    fn turning_off_a_plugin_with_a_subtable_writes_to_its_own_table() {
        let body = json!({ "enabled": { "tg": false } });
        let off = edit(Path::new("config.toml"), NESTED, &body, &no_env).unwrap();
        assert!(off.contains("chat_id = 5\nenabled = false\n"), "{off}");
        assert!(
            !view(&off, &no_env, &|_| None).unwrap()["enabled"]["tg"]
                .as_bool()
                .unwrap()
        );
    }

    #[test]
    fn a_token_in_a_subtable_is_neither_shown_nor_editable_nor_lost() {
        let shown = view(NESTED, &no_env, &|_| None).unwrap();
        assert!(!shown["plugins"]["tg"].as_str().unwrap().contains("secret"));
        let path = Path::new("config.toml");
        let edit_tg =
            |text: &str| edit(path, NESTED, &json!({ "plugins": { "tg": text } }), &no_env);
        let after = edit_tg("chat_id = 5\n[telegram]\nchat = 2\n").unwrap();
        assert!(after.contains("bot_token = \"secret\"") && after.contains("chat = 2"));
        assert!(after.contains("[pyball.plugins.tg.telegram] # the bot"));
        let after = edit_tg("chat_id = 5\n").unwrap();
        assert!(after.contains("bot_token = \"secret\"") && !after.contains("chat = 1"));
        let refused = edit_tg("[telegram]\nbot_token = \"mine\"\n").unwrap_err();
        assert_eq!(refused.code, "forbidden_key");
    }

    #[test]
    fn a_token_in_a_subtable_counts_as_ignored_on_import() {
        let plan = plan_of(NESTED, NESTED, &no_env).unwrap();
        assert_eq!(plan["ignored"]["tokens"], 1);
        assert_eq!(plan["apply"]["plugins"], json!({}));
    }
}
