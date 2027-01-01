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

//! Reading a pasted callup: its players, numbered or bulleted under an optional
//! `Reservas` or `Reserves` line, matched against the club's; and its date, from the first line written
//! in the club's `display_date_format`, day and month names in the `locale`'s language.

use std::sync::LazyLock;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use regex::{Captures, Regex};
use serde_json::{Value, json};

use crate::data::Player;
use crate::players::fuzzy::{fold, ratio};

/// The titulars and the reserves of `text`, each `{raw, player_id, name, confidence,
/// candidates}`: a sure match has a player, any other up to three candidates.
pub fn players(text: &str, players: &[Player]) -> (Vec<Value>, Vec<Value>) {
    let (mut titulars, mut reserves) = (vec![], vec![]);
    let mut in_reserves = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if RESERVES.is_match(line) {
            in_reserves = true;
            continue;
        }
        let numbered = NUMBERED.captures(line);
        let bulleted = BULLETED.captures(line);
        match (numbered, bulleted) {
            (Some(name), _) if !in_reserves => titulars.push(match_name(&name[1], players)),
            (Some(name), _) => reserves.push(match_name(&name[1], players)),
            (None, Some(name)) if in_reserves => reserves.push(match_name(&name[1], players)),
            _ => {}
        }
    }
    (titulars, reserves)
}

/// The date of the first line of `text` written in `date_format`, read once cleaned of
/// emoji, markdown and a leading `Label:`; `None` if no line holds one. Names are Spanish
/// for an `es` `locale`, else English. A format without a time takes `default_hour`; one
/// without a year takes the date coming after `now`, or past it by up to 7 days.
pub fn date(
    text: &str,
    date_format: &str,
    locale: &str,
    default_hour: &str,
    now: NaiveDateTime,
) -> Option<NaiveDateTime> {
    let pattern = pattern(date_format)?;
    let names = names(locale);
    let reader = DateReader {
        names,
        default_hour,
        now,
    };
    for line in text.lines() {
        let line = line.replace(['*', '`'], "");
        let cleaned = LEADING_NON_WORD.replace(line.trim(), "");
        let unlabelled = LABEL.replace(&cleaned, "");
        for candidate in [&cleaned, &unlabelled] {
            if let Some(date) = pattern.captures(candidate).and_then(|c| reader.date(&c)) {
                return Some(date);
            }
        }
    }
    None
}

/// The name of `month`, 1 for January, lowercase in the `locale`'s language: Spanish for
/// an `es` locale, English otherwise.
pub fn month_name(month: u32, locale: &str) -> &'static str {
    names(locale).0[month as usize - 1]
}

/// The names of the `locale`'s language: Spanish for an `es` locale, English otherwise.
fn names(locale: &str) -> &'static Names {
    if locale.to_lowercase().starts_with("es") {
        &SPANISH
    } else {
        &ENGLISH
    }
}

/// Month and weekday names, folded, January and Monday first.
type Names = ([&'static str; 12], [&'static str; 7]);

/// The Spanish month and weekday names.
const SPANISH: Names = (
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    [
        "lunes",
        "martes",
        "miercoles",
        "jueves",
        "viernes",
        "sabado",
        "domingo",
    ],
);

/// The English month and weekday names.
const ENGLISH: Names = (
    [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ],
    [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
);

/// A line opening the reserves: `reserva` or `reservas`.
static RESERVES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(reservas?|reserves?)").unwrap());
/// A numbered line, `1. name`, capturing the name.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\s*(.+)").unwrap());
/// A bulleted line, `- name` or `• name`, capturing the name.
static BULLETED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[-•]\s*(.+)").unwrap());
/// A note in square brackets, with the spaces before it.
static NOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\[[^\]]*\]").unwrap());
/// A zero-width character.
static ZERO_WIDTH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("[\u{2060}\u{200b}\u{200c}\u{200d}\u{feff}]").unwrap());
/// A character a name does not have: parentheses are part of it, as in `Diego (José G)`.
static NOT_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\w\s\-()]").unwrap());
/// The non-word characters opening a line.
static LEADING_NON_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W+").unwrap());
/// A label opening a line, such as `Fecha: `.
static LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^\W\d_][^:]*:\s+").unwrap());

/// A score at which a candidate is sure.
const CONFIDENT: f64 = 0.9;
/// The least score a candidate needs.
const CANDIDATE: f64 = 0.5;

/// Reads the meetup date of a call-up's lines.
struct DateReader<'a> {
    /// The month and weekday names of the call-up's language.
    names: &'a Names,
    /// The hour of a date with none, `HH:MM`.
    default_hour: &'a str,
    /// Now: a date with no year takes the one after it, or up to 7 days before it.
    now: NaiveDateTime,
}

impl DateReader<'_> {
    /// The date the captured fields name, or `None` when they name no valid date.
    fn date(&self, fields: &Captures) -> Option<NaiveDateTime> {
        let field = |name: &str| fields.name(name).map(|m| m.as_str());
        let month = match field("m") {
            Some(month) => month.parse().ok()?,
            None => number(&self.names.0, field("B").or(field("b"))?)?,
        };
        if let Some(weekday) = field("A").or(field("a")) {
            number(&self.names.1, weekday)?;
        }
        let day: u32 = field("d")?.parse().ok()?;
        let (hour, minute) = match field("H") {
            Some(hour) => (
                hour.parse().ok()?,
                field("M").map_or(Some(0), |m| m.parse().ok())?,
            ),
            None => default_hour(self.default_hour),
        };
        let mut year = field("Y").and_then(|y| y.parse::<i32>().ok());
        if let Some(short) = field("y") {
            year = Some(2000 + short.parse::<i32>().ok()?);
        }
        let at =
            |year: i32| NaiveDate::from_ymd_opt(year, month, day)?.and_hms_opt(hour, minute, 0);
        let date = at(year.unwrap_or(self.now.year()))?;
        if year.is_none() && date < self.now - Duration::days(7) {
            return at(date.year() + 1);
        }
        Some(date)
    }
}

/// The regex of what strftime `date_format` writes, or `None` for a directive other than
/// `%d %m %Y %y %H %M %A %a %B %b` (each also with a `-` flag) and `%%`.
fn pattern(date_format: &str) -> Option<Regex> {
    let mut pattern = String::from("(?i)^(?:");
    let mut chars = date_format.chars().peekable();
    let mut literal = String::new();
    while let Some(c) = chars.next() {
        if c != '%' {
            literal.push(c);
            continue;
        }
        let flag = chars.next_if_eq(&'-').is_some();
        let directive = chars.next()?;
        if directive == '%' && !flag {
            literal.push('%');
            continue;
        }
        pattern += &literal_pattern(&std::mem::take(&mut literal));
        pattern += match directive {
            'd' => r"(?P<d>\d{1,2})",
            'm' => r"(?P<m>\d{1,2})",
            'Y' => r"(?P<Y>\d{4})",
            'y' => r"(?P<y>\d{2})",
            'H' => r"(?P<H>\d{1,2})",
            'M' => r"(?P<M>\d{2})",
            'A' => r"(?P<A>[^\W\d_]+)",
            'a' => r"(?P<a>[^\W\d_]+)\.?",
            'B' => r"(?P<B>[^\W\d_]+)",
            'b' => r"(?P<b>[^\W\d_]+)\.?",
            _ => return None,
        };
    }
    pattern += &literal_pattern(&literal);
    // A directive used twice names its group twice, which does not compile.
    Regex::new(&(pattern + ")$")).ok()
}

/// The regex of literal text, any run of spaces matching any whitespace.
fn literal_pattern(literal: &str) -> String {
    if literal.is_empty() {
        return String::new();
    }
    let words: Vec<String> = literal.split(' ').map(regex::escape).collect();
    words.join(r"\s+")
}

/// The 1-based number of `word` among `names`, in full or by its first three letters.
fn number<const N: usize>(names: &[&str; N], word: &str) -> Option<u32> {
    let word = fold(word);
    let index = names.iter().position(|n| word == *n || word == n[..3])?;
    Some(index as u32 + 1)
}

/// The hour and minute of `default_hour` (`HH:MM`), or 20:00 if it holds none.
fn default_hour(default_hour: &str) -> (u32, u32) {
    let parsed = default_hour
        .split_once(':')
        .and_then(|(h, m)| Some((h.trim().parse().ok()?, m.trim().parse().ok()?)));
    parsed.unwrap_or((20, 0))
}

/// The match of a callup line `raw` among `players`: an exact name ignoring case is sure;
/// else the players scoring at least [`CANDIDATE`], taken if exactly one reaches
/// [`CONFIDENT`].
fn match_name(raw: &str, players: &[Player]) -> Value {
    let cleaned = clean_name(raw);
    let lowered = cleaned.to_lowercase();
    if let Some(player) = players.iter().find(|p| p.name.to_lowercase() == lowered) {
        return found(raw, player, 1.0);
    }
    let mut scored: Vec<(f64, &Player)> = players
        .iter()
        .map(|p| (score(&lowered, &p.name.to_lowercase()), p))
        .filter(|(confidence, _)| *confidence >= CANDIDATE)
        .collect();
    scored.sort_by(|x, y| y.0.total_cmp(&x.0));
    let Some(&(top, best)) = scored.first() else {
        return unmatched(raw, 0.0, vec![]);
    };
    if scored.iter().filter(|(c, _)| *c >= CONFIDENT).count() == 1 {
        return found(raw, best, top);
    }
    let candidates = scored
        .iter()
        .take(3)
        .map(|(c, p)| json!({ "player_id": p.id, "name": p.name, "confidence": c }))
        .collect();
    unmatched(raw, top, candidates)
}

/// `raw` without notes in square brackets, zero-width characters and emoji.
fn clean_name(raw: &str) -> String {
    let text = NOTE.replace_all(raw, "");
    let text = ZERO_WIDTH.replace_all(&text, "");
    NOT_NAME.replace_all(&text, "").trim().to_owned()
}

/// How well `query` matches `name` as a whole or any of its words.
fn score(query: &str, name: &str) -> f64 {
    let words = name.split_whitespace().map(|word| ratio(query, word));
    words.fold(ratio(query, name), f64::max)
}

/// A name matched to `player`.
fn found(raw: &str, player: &Player, confidence: f64) -> Value {
    json!({
        "raw": raw, "player_id": player.id, "name": player.name, "confidence": confidence,
        "candidates": [],
    })
}

/// A name matched to no player, with its closest `candidates`.
fn unmatched(raw: &str, confidence: f64, candidates: Vec<Value>) -> Value {
    json!({
        "raw": raw, "player_id": null, "name": null, "confidence": confidence,
        "candidates": candidates,
    })
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::data::Group;

    /// The player, or the candidates, that a callup line `raw` matches among `names`.
    fn matched(raw: &str, names: &[&str]) -> Result<String, Vec<String>> {
        let players: Vec<Player> = (0..)
            .zip(names)
            .map(|(n, name)| Player {
                id: Uuid::from_u128(n),
                name: (*name).to_owned(),
                group: Group::Regular,
                position: None,
                skill: None,
            })
            .collect();
        let found = match_name(raw, &players);
        let text = |value: &Value| value.as_str().map(str::to_owned);
        text(&found["name"]).ok_or_else(|| {
            let candidates = found["candidates"].as_array().unwrap();
            candidates.iter().filter_map(|c| text(&c["name"])).collect()
        })
    }

    #[test]
    fn parentheses_are_part_of_the_name() {
        let names = ["Diego (Luvo)", "Diego (José G)", "Luis (José G)", "Bruno"];
        for raw in ["Diego (José G)", "diego (josé g)", "Diego (Jose G)"] {
            assert_eq!(matched(raw, &names), Ok("Diego (José G)".into()), "{raw}");
        }
        let doubtful = |raw: &str| matched(raw, &names).unwrap_err();
        assert_eq!(doubtful("Diego"), ["Diego (Luvo)", "Diego (José G)"]);
        assert!(doubtful("Luis (otro)").contains(&"Luis (José G)".to_owned()));
        assert_eq!(doubtful("Bruno (portero)"), ["Bruno"]);
    }

    #[test]
    fn a_note_in_square_brackets_is_ignored() {
        let names = ["Diego (Luvo)", "Diego (José G)", "Bruno"];
        assert_eq!(matched("Bruno [portero]", &names), Ok("Bruno".into()));
        let noted = matched("🧤 Diego (Luvo) [portero]", &names);
        assert_eq!(noted, Ok("Diego (Luvo)".into()));
    }

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap()
    }

    fn read(text: &str, format: &str, locale: &str) -> Option<NaiveDateTime> {
        date(text, format, locale, "20:00", at("2026-11-30 10:00"))
    }

    #[test]
    fn a_date_without_a_year_is_the_coming_one() {
        assert_eq!(read("2/12", "%d/%m", "en"), Some(at("2026-12-02 20:00")));
        assert_eq!(read("25/11", "%d/%m", "en"), Some(at("2026-11-25 20:00")));
        assert_eq!(read("1/11", "%d/%m", "en"), Some(at("2027-11-01 20:00")));
    }

    #[test]
    fn names_follow_the_locale_full_or_abbreviated_accents_optional() {
        let format = "%a %-d %b %H:%M";
        let expected = Some(at("2026-12-02 19:30"));
        assert_eq!(read("mié 2 dic 19:30", format, "es_ES.UTF-8"), expected);
        assert_eq!(read("Wed. 2 Dec 19:30", format, "en_US.UTF-8"), expected);
        assert_eq!(read("mie 2 dic 19:30", format, "en_US.UTF-8"), None);
    }

    /// The headers `/manage` copies, as web/tests/dates.test.js writes them.
    #[test]
    fn a_header_copied_from_manage_reads_back() {
        let expected = Some(at("2026-12-02 20:00"));
        let spanish = "📅 *Convocatoria: Miércoles 2 de diciembre · 20:00*\n📍 *Campo*\n\n1. Ana";
        let read_es = read(spanish, "%A %-d de %B · %H:%M", "es_ES.UTF-8");
        assert_eq!(read_es, expected);
        let english = "📅 *Convocatoria: Wednesday, 2 December · 20:00*\n\n1. Ana";
        assert_eq!(read(english, "%A, %-d %B · %H:%M", "en_US.UTF-8"), expected);
        let format = "%a %-d %b %H:%M";
        let september = Some(at("2027-09-05 09:05"));
        assert_eq!(read("Sáb 5 sep 09:05", format, "es"), september);
        assert_eq!(read("Sat 5 Sep 09:05", format, "en"), september);
    }

    #[test]
    fn a_line_is_read_once_cleaned_of_markdown_and_its_label() {
        let text = "📅 *Convocatoria:* `2026-12-02 21:30`\n1. Ana";
        let read = read(text, "%Y-%m-%d %H:%M", "es");
        assert_eq!(read, Some(at("2026-12-02 21:30")));
    }

    #[test]
    fn an_impossible_date_or_an_unknown_directive_reads_nothing() {
        assert_eq!(read("2026-02-30", "%Y-%m-%d", "en"), None);
        assert_eq!(read("2026-12-02 X", "%Y-%m-%d %Z", "en"), None);
        assert_eq!(read("2026-12-02 2026", "%Y-%m-%d %Y", "en"), None);
    }
}
