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

//! The core's messages, from the `lang/<locale>.json` tables built into the binary and the
//! club's own in its `data/lang/core/` folder: the club's locale, then its language, then
//! English, key by key, a club file over the built-in one of its name.

use std::collections::HashMap;
use std::path::Path;

/// The language every table falls back to.
const DEFAULT_LANGUAGE: &str = "en";

/// The tables of `lang/`, by the locale or language they are for.
const TABLES: &[(&str, &str)] = &[
    ("en", include_str!("../lang/en.json")),
    ("es", include_str!("../lang/es.json")),
    ("es_ES", include_str!("../lang/es_ES.json")),
];

/// The messages of one locale, over its language's over English's.
#[derive(Debug, Clone, PartialEq)]
pub struct Messages(HashMap<String, String>);

impl Messages {
    /// The messages of `locale` (such as `es_AR.UTF-8`), with the `<name>.json` files of
    /// `club_dir` over the built-in tables. Warns on stderr when the exact locale has no
    /// table; `C` and `POSIX` are English without a warning.
    pub fn load(locale: &str, club_dir: &Path) -> Self {
        Self::from_tables(TABLES, &club_tables(club_dir), locale)
    }

    /// The messages of `locale` from `tables` and the `club` tables over them, each a
    /// language or locale name and the text of its JSON file.
    fn from_tables(tables: &[(&str, &str)], club: &[(String, String)], locale: &str) -> Self {
        let exact = locale.split(['.', '@']).next().unwrap_or_default();
        let language = exact.split('_').next().unwrap_or_default();
        let has = |name: &str| {
            tables.iter().any(|(table, _)| *table == name) || club.iter().any(|(t, _)| t == name)
        };
        let mut chain = vec![DEFAULT_LANGUAGE];
        for name in [language, exact] {
            if has(name) && !chain.contains(&name) {
                chain.push(name);
            }
        }
        if !has(exact) && !["C", "POSIX"].contains(&exact) {
            eprintln!(
                "warning: no messages for {exact}, using {}. Open a PR to add \
                 lang/{exact}.json or put it in the club's data/lang/core/",
                chain.last().unwrap_or(&DEFAULT_LANGUAGE),
            );
        }
        let mut messages = HashMap::new();
        for name in chain {
            let built_in = tables.iter().filter(|(table, _)| *table == name);
            let club = club.iter().filter(|(table, _)| table == name);
            for text in built_in
                .map(|(_, text)| *text)
                .chain(club.map(|(_, t)| t.as_str()))
            {
                let table: HashMap<String, String> =
                    serde_json::from_str(text).unwrap_or_else(|e| panic!("lang/{name}.json: {e}"));
                messages.extend(table);
            }
        }
        Self(messages)
    }

    /// The name of the team color `color` in the club's language; `color` itself when
    /// there is no message for it.
    pub fn color(&self, color: &str) -> String {
        self.0
            .get(&format!("color.{color}"))
            .map_or_else(|| color.to_owned(), String::clone)
    }

    /// The message `key` with each `{name}` replaced by its value in `params`; `key` itself
    /// when there is no such message.
    pub fn t(&self, key: &str, params: &[(&str, &str)]) -> String {
        let mut text = self
            .0
            .get(key)
            .map_or_else(|| key.to_owned(), String::clone);
        for (name, value) in params {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }
}

/// The `<name>.json` files of `dir` as name and text; a file that is not a JSON object of
/// strings is warned about on stderr and left out.
fn club_tables(dir: &Path) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut tables = Vec::new();
    for path in entries.flatten().map(|entry| entry.path()) {
        let (Some("json"), Some(name)) = (
            path.extension().and_then(|e| e.to_str()),
            path.file_stem().and_then(|n| n.to_str()),
        ) else {
            continue;
        };
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                serde_json::from_str::<HashMap<String, String>>(&text)
                    .map(|_| text)
                    .map_err(|e| e.to_string())
            }) {
            Ok(text) => tables.push((name.to_owned(), text)),
            Err(e) => eprintln!("warning: ignoring {}: {e}", path.display()),
        }
    }
    tables
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[(&str, &str)] = &[
        ("en", r#"{"hi": "Hi {name}", "only_en": "English"}"#),
        ("es", r#"{"hi": "Hola {name}"}"#),
        ("es_ES", r#"{"bye": "Adiós"}"#),
    ];

    #[test]
    fn a_locale_layers_over_its_language_over_english() {
        let messages = Messages::from_tables(SAMPLE, &[], "es_ES.UTF-8");
        assert_eq!(messages.t("hi", &[("name", "Ana")]), "Hola Ana");
        assert_eq!(messages.t("only_en", &[]), "English");
        assert_eq!(messages.t("bye", &[]), "Adiós");
    }

    #[test]
    fn a_club_file_layers_over_the_built_in_and_adds_locales() {
        let club = [
            ("es".to_owned(), r#"{"hi": "Buenas {name}"}"#.to_owned()),
            ("es_AR".to_owned(), r#"{"bye": "Chau"}"#.to_owned()),
        ];
        let messages = Messages::from_tables(SAMPLE, &club, "es_AR");
        assert_eq!(messages.t("hi", &[("name", "Ana")]), "Buenas Ana");
        assert_eq!(messages.t("bye", &[]), "Chau");
        assert_eq!(messages.t("only_en", &[]), "English");
    }

    #[test]
    fn a_bad_club_file_is_left_out_and_a_missing_color_is_its_name() {
        let dir = std::env::temp_dir().join(format!("pyball-lang-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("es.json"), "{oops").unwrap();
        std::fs::write(dir.join("es_AR.json"), r#"{"color.red": "rojo"}"#).unwrap();
        let tables = club_tables(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(tables.len(), 1);
        let messages = Messages::from_tables(SAMPLE, &tables, "es_AR");
        assert_eq!(messages.color("red"), "rojo");
        assert_eq!(messages.color("lime"), "lime");
    }

    #[test]
    fn c_and_unknown_languages_are_english() {
        for locale in ["C.UTF-8", "POSIX", "fr_FR", ""] {
            let messages = Messages::from_tables(SAMPLE, &[], locale);
            assert_eq!(messages.t("hi", &[("name", "Ana")]), "Hi Ana");
        }
        assert_eq!(
            Messages::from_tables(SAMPLE, &[], "en").t("nope", &[]),
            "nope"
        );
    }

    #[test]
    fn every_table_has_the_keys_of_english() {
        let keys = |text: &str| -> Vec<String> {
            let table: std::collections::BTreeMap<String, String> =
                serde_json::from_str(text).unwrap();
            table.into_keys().collect()
        };
        let english = keys(TABLES[0].1);
        for (name, text) in TABLES.iter().filter(|(name, _)| !name.contains('_')) {
            assert_eq!(keys(text), english, "{name}");
        }
    }
}
