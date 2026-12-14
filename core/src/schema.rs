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

//! Settings schemas: a plugin's description of its own keys, from which `/manage` draws a
//! form. A bundled plugin's is `plugins/<name>/settings.json`, built in; the workspace's
//! `plugins/<name>.settings.json` gives any plugin one, over the built-in one.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::config::plugin_key_editable;

/// The schemas of the bundled plugins, by plugin name.
const BUNDLED: [(&str, &str); 3] = [
    (
        "activity",
        include_str!("../../plugins/activity/settings.json"),
    ),
    ("siesta", include_str!("../../plugins/siesta/settings.json")),
    (
        "telegram",
        include_str!("../../plugins/telegram/settings.json"),
    ),
];

/// The largest integer a page holds exactly.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// A text in each locale or language it is written in.
type Label = BTreeMap<String, String>;

/// A plugin's settings schema.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    /// The keys the form shows, in order.
    pub fields: Vec<Field>,
}

/// One key of a plugin's table.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// The key, dotted for a sub-table's: `telegram.chat_id`.
    pub key: String,
    /// What the key holds.
    #[serde(rename = "type")]
    pub kind: Kind,
    /// What the form calls it, unless the page's messages name it.
    #[serde(default)]
    pub label: Label,
    /// The values of a `choice`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// What the plugin takes when the key is unset, shown in the empty field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    /// Whether the plugin needs it, which the form says.
    #[serde(default)]
    pub required: bool,
}

/// What a field holds, which decides how the form asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Any text.
    Text,
    /// A whole number.
    Number,
    /// A list of whole numbers.
    Numbers,
    /// `true` or `false`.
    Boolean,
    /// `HH:MM`.
    Time,
    /// A day, 1 (Monday) to 7 (Sunday).
    Weekday,
    /// One of the field's choices.
    Choice,
}

/// A value a `choice` field may take.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// What is written to `config.toml`.
    pub value: Value,
    /// What the form calls it, unless the page's messages name it.
    #[serde(default)]
    pub label: Label,
}

/// The schema of the plugin `name`: the workspace's file, else the built-in one. None when
/// there is neither, or the file cannot be read as a schema.
pub fn load(workspace: &Path, name: &str) -> Option<Schema> {
    let path = workspace
        .join("plugins")
        .join(format!("{name}.settings.json"));
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BUNDLED
            .iter()
            .find(|(bundled, _)| *bundled == name)?
            .1
            .to_owned(),
        Err(error) => {
            tracing::warn!("{} cannot be read: {error}", path.display());
            return None;
        }
    };
    match parse(&text) {
        Ok(schema) => Some(schema),
        Err(error) => {
            tracing::warn!("{} is not a settings schema: {error}", path.display());
            None
        }
    }
}

/// The schema in `text`, without the fields `/manage` may not edit.
fn parse(text: &str) -> serde_json::Result<Schema> {
    let mut schema: Schema = serde_json::from_str(text)?;
    schema.fields.retain(|field| editable(&field.key));
    Ok(schema)
}

/// Whether `/manage` edits the dotted `key`: a key of the plugin's own, holding no token.
fn editable(key: &str) -> bool {
    let mut parts = key.split('.');
    parts.next().is_some_and(plugin_key_editable) && !parts.any(|part| part.contains("token"))
}

impl Schema {
    /// What `/manage` draws the form of `own`, a plugin's own keys, from: the `fields`, the
    /// `values` of those set, and as `toml` every other key. A value its field cannot show
    /// stays in `toml`; an empty text is an unset key, as plugins read it.
    pub fn form(&self, mut own: toml::Table) -> Result<Value, String> {
        let mut values = Map::new();
        for field in &self.fields {
            let parts: Vec<&str> = field.key.split('.').collect();
            if let Some(value) = take(&mut own, &parts, field) {
                values.insert(field.key.clone(), value);
            }
        }
        let rest = toml::to_string(&own).map_err(|e| format!("{e}"))?;
        Ok(json!({ "fields": self.fields, "values": values, "toml": rest }))
    }
}

/// Remove the value at `parts` from `table` and return it, when `field` can show it. An
/// empty text is removed and not returned. A sub-table this empties goes too.
fn take(table: &mut toml::Table, parts: &[&str], field: &Field) -> Option<Value> {
    let (first, rest) = parts.split_first()?;
    if rest.is_empty() {
        let value = json!(table.get(*first)?);
        if value == "" {
            table.remove(*first);
            return None;
        }
        if !fits(&value, field) {
            return None;
        }
        table.remove(*first);
        return Some(value);
    }
    let sub = table.get_mut(*first)?.as_table_mut()?;
    let held = !sub.is_empty();
    let value = take(sub, rest, field);
    if held && sub.is_empty() {
        table.remove(*first);
    }
    value
}

/// Whether the form's input for `field` can show `value`.
fn fits(value: &Value, field: &Field) -> bool {
    let number = |value: &Value| {
        value
            .as_i64()
            .or_else(|| value.as_str()?.parse().ok())
            .filter(|n: &i64| n.unsigned_abs() <= MAX_SAFE_INTEGER)
    };
    match field.kind {
        Kind::Text => value.is_string(),
        Kind::Number => number(value).is_some(),
        Kind::Numbers => value
            .as_array()
            .is_some_and(|all| all.iter().all(|v| number(v).is_some())),
        Kind::Boolean => value.is_boolean(),
        Kind::Time => value.as_str().is_some_and(|time| {
            time.len() == 5 && chrono::NaiveTime::parse_from_str(time, "%H:%M").is_ok()
        }),
        Kind::Weekday => number(value).is_some_and(|day| (1..=7).contains(&day)),
        Kind::Choice => field.choices.iter().any(|choice| &choice.value == value),
    }
}

/// The TOML of a saved form: `rest`, its keys the form does not show, with each of `values`
/// set at its dotted key. `Err` names the key that cannot be set.
pub fn join(rest: toml::Table, values: &Map<String, Value>) -> Result<String, String> {
    let mut table = rest;
    for (key, value) in values {
        let value = toml::Value::try_from(value).map_err(|_| key.clone())?;
        let mut parts: Vec<&str> = key.split('.').collect();
        let last = parts.pop().unwrap_or_default();
        let mut at = &mut table;
        for part in parts {
            at = at
                .entry(part)
                .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                .as_table_mut()
                .ok_or_else(|| key.clone())?;
        }
        at.insert(last.to_owned(), value);
    }
    toml::to_string(&table).map_err(|e| format!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A schema with a field of each kind.
    const SCHEMA: &str = r#"{"fields": [
        {"key": "zone", "type": "text", "label": {}},
        {"key": "ids", "type": "numbers", "label": {}},
        {"key": "on", "type": "boolean", "label": {}},
        {"key": "time", "type": "time", "label": {}},
        {"key": "day", "type": "weekday", "label": {}},
        {"key": "how", "type": "choice", "label": {}, "choices": [{"value": "a", "label": {}}]},
        {"key": "chat.id", "type": "number", "label": {}},
        {"key": "chat.bot_token", "type": "text", "label": {}},
        {"key": "command", "type": "text", "label": {}}
    ]}"#;

    #[test]
    fn every_bundled_schema_parses_and_offers_only_editable_keys() {
        for (name, text) in BUNDLED {
            let schema: Schema = serde_json::from_str(text).unwrap();
            for field in schema.fields {
                assert!(editable(&field.key), "{name}: {}", field.key);
            }
        }
    }

    #[test]
    fn a_form_splits_what_it_shows_from_the_rest_and_joins_them_back() {
        let own: toml::Table = "zone = \"x\"\nids = [1, \"2\"]\non = true\ntime = \"9h\"\n\
            day = 8\nhow = \"a\"\nextra = 1\n[chat]\nid = \"-5\"\n"
            .parse()
            .unwrap();
        let form = parse(SCHEMA).unwrap().form(own).unwrap();
        assert_eq!(form["fields"].as_array().unwrap().len(), 7);
        assert_eq!(
            form["values"],
            json!({ "zone": "x", "ids": [1, "2"], "on": true, "how": "a", "chat.id": "-5" })
        );
        assert_eq!(form["toml"], "day = 8\nextra = 1\ntime = \"9h\"\n");

        let values = json!({ "chat.id": -6, "on": false });
        let joined = join(
            form["toml"].as_str().unwrap().parse().unwrap(),
            values.as_object().unwrap(),
        );
        let joined: toml::Table = joined.unwrap().parse().unwrap();
        assert_eq!(joined["chat"]["id"].as_integer(), Some(-6));
        assert_eq!(joined["extra"].as_integer(), Some(1));
        assert_eq!(joined["on"].as_bool(), Some(false));
    }

    #[test]
    fn an_empty_text_is_an_unset_field() {
        let own = "time = \"\"\n[chat]\nid = \"\"\n".parse().unwrap();
        let form = parse(SCHEMA).unwrap().form(own).unwrap();
        assert_eq!(form["values"], json!({}));
        assert_eq!(form["toml"], "");
    }

    #[test]
    fn a_key_under_a_value_cannot_be_set() {
        let rest = "chat = 1\n".parse().unwrap();
        let values = json!({ "chat.id": 2 });
        assert_eq!(
            join(rest, values.as_object().unwrap()),
            Err("chat.id".to_owned())
        );
    }

    #[test]
    fn the_workspace_file_wins_and_a_broken_one_gives_none() {
        let workspace = tempfile::tempdir().unwrap();
        assert!(load(workspace.path(), "siesta").is_some());
        assert!(load(workspace.path(), "mine").is_none());
        std::fs::create_dir(workspace.path().join("plugins")).unwrap();
        std::fs::write(workspace.path().join("plugins/siesta.settings.json"), "{").unwrap();
        assert!(load(workspace.path(), "siesta").is_none());
    }
}
