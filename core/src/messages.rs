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

//! The core's messages, from the `lang/<locale>.json` tables built into the binary: the
//! club's locale, then its language, then English, key by key.

use std::collections::HashMap;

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
    /// The messages of `locale` (such as `es_AR.UTF-8`). Warns on stderr when the exact
    /// locale has no table; `C` and `POSIX` are English without a warning.
    pub fn load(locale: &str) -> Self {
        Self::from_tables(TABLES, locale)
    }

    /// The messages of `locale` from `tables`, each a language or locale name and the text
    /// of its JSON file.
    fn from_tables(tables: &[(&str, &str)], locale: &str) -> Self {
        let exact = locale.split(['.', '@']).next().unwrap_or_default();
        let language = exact.split('_').next().unwrap_or_default();
        let has = |name: &str| tables.iter().any(|(table, _)| *table == name);
        let mut chain = vec![DEFAULT_LANGUAGE];
        for name in [language, exact] {
            if has(name) && !chain.contains(&name) {
                chain.push(name);
            }
        }
        if !has(exact) && !["C", "POSIX"].contains(&exact) {
            let available: Vec<&str> = tables.iter().map(|(name, _)| *name).collect();
            eprintln!(
                "warning: no messages for {exact}, using {}; available: {}. \
                 Open a PR to add lang/{exact}.json",
                chain.last().unwrap_or(&DEFAULT_LANGUAGE),
                available.join(", ")
            );
        }
        let mut messages = HashMap::new();
        for name in chain {
            if let Some((_, text)) = tables.iter().find(|(table, _)| *table == name) {
                let table: HashMap<String, String> =
                    serde_json::from_str(text).unwrap_or_else(|e| panic!("lang/{name}.json: {e}"));
                messages.extend(table);
            }
        }
        Self(messages)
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
        let messages = Messages::from_tables(SAMPLE, "es_ES.UTF-8");
        assert_eq!(messages.t("hi", &[("name", "Ana")]), "Hola Ana");
        assert_eq!(messages.t("only_en", &[]), "English");
        assert_eq!(messages.t("bye", &[]), "Adiós");
    }

    #[test]
    fn c_and_unknown_languages_are_english() {
        for locale in ["C.UTF-8", "POSIX", "fr_FR", ""] {
            let messages = Messages::from_tables(SAMPLE, locale);
            assert_eq!(messages.t("hi", &[("name", "Ana")]), "Hi Ana");
        }
        assert_eq!(Messages::from_tables(SAMPLE, "en").t("nope", &[]), "nope");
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
