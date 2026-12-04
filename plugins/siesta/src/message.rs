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

//! Telegram messages in the club's language (HTML parse mode).

use chrono::{Datelike, NaiveDateTime};
use pyball_client::Messages;

/// The tables of `lang/`, by the locale or language they are for.
pub const TABLES: &[(&str, &str)] = &[
    ("en", include_str!("lang/en.json")),
    ("es", include_str!("lang/es.json")),
    ("es_ES", include_str!("lang/es_ES.json")),
];

/// A meetup as the messages show it: names, not ids.
pub struct MeetupView {
    #[allow(clippy::missing_docs_in_private_items)]
    pub date: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub location: String,
    /// The players' names.
    pub players: Vec<String>,
    /// Each team's name and its players' names.
    pub teams: Option<Vec<(String, Vec<String>)>>,
}

/// One row of the siesta list as shown to the group.
pub struct SiestaRow {
    /// The regular's name.
    pub name: String,
    /// Times the regular was left out.
    pub outs: u32,
}

/// What a draw message reports.
pub struct DrawSummary<'a> {
    /// The meetup drawn on.
    pub meetup: &'a MeetupView,
    /// How many players had signed up.
    pub signed_up: usize,
    /// The names of the players left out.
    pub left_out: Vec<String>,
    /// The siesta list after the draw.
    pub siesta: Vec<SiestaRow>,
}

/// The message announcing a draw.
pub fn draw_message(d: &DrawSummary, m: &Messages) -> String {
    let mut s = header("🎲", "title_draw", d.meetup, m);
    let out = d.left_out.len();
    let signed_up = d.signed_up.to_string();
    if out == 0 {
        s += &m.t("everyone_plays", &[("signed_up", &signed_up)]);
    } else {
        let playing = (d.signed_up - out).to_string();
        s += &m.t(
            "signed_up_and_playing",
            &[("signed_up", &signed_up), ("playing", &playing)],
        );
    }
    if out > 0 {
        s += &m.t("sitting_out", &[]);
        s += &bullets(&d.left_out);
    }
    s += &lineup(d.meetup, m);
    s += &siesta_table(&d.siesta, m);
    s
}

/// The message saying the meetup is not full and the substitute search opens.
pub fn not_full_message(meetup: &MeetupView, capacity: usize, m: &Messages) -> String {
    let mut s = header("📣", "title_callup", meetup, m);
    s += &m.t(
        "not_full",
        &[
            ("signed_up", &meetup.players.len().to_string()),
            ("capacity", &capacity.to_string()),
        ],
    );
    s
}

/// The message announcing that `player_in` got a spot, instead of `player_out` if given.
pub fn reinstate_message(
    meetup: &MeetupView,
    player_in: &str,
    player_out: Option<&str>,
    siesta: &[SiestaRow],
    m: &Messages,
) -> String {
    let mut s = header("🔄", "title_change", meetup, m);
    match player_out {
        Some(out) => s += &m.t("swap", &[("out", &esc(out)), ("in", &esc(player_in))]),
        None => s += &m.t("comes_in", &[("in", &esc(player_in))]),
    }
    s += &m.t("rest_back", &[("name", &esc(player_in))]);
    s += &lineup(meetup, m);
    s += &siesta_table(siesta, m);
    s
}

/// Plain-text version for the terminal (dry runs, no Telegram configured).
pub fn to_plain(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The message's first lines: `emoji`, the message `title_key`, the meetup's date and its
/// location.
fn header(emoji: &str, title_key: &str, meetup: &MeetupView, m: &Messages) -> String {
    let mut s = format!(
        "{emoji} <b>{} · {}</b>\n",
        m.t(title_key, &[]),
        esc(&written_date(&meetup.date, m))
    );
    if !meetup.location.is_empty() {
        s += &format!("📍 {}\n", esc(&meetup.location));
    }
    s
}

/// `names` as a bulleted list.
fn bullets(names: &[String]) -> String {
    names.iter().map(|n| format!("• {}\n", esc(n))).collect()
}

/// The meetup's teams, or its players before there are teams.
fn lineup(meetup: &MeetupView, m: &Messages) -> String {
    match &meetup.teams {
        Some(teams) => {
            let mut s = m.t("teams", &[]);
            for (name, players) in teams {
                let names: Vec<String> = players.iter().map(|p| esc(p)).collect();
                s += &format!("👕 <b>{}</b>: {}\n", esc(name), names.join(", "));
            }
            s
        }
        None => m.t("playing", &[]) + &bullets(&meetup.players),
    }
}

/// The regulars left out at least once, most often first.
fn siesta_table(rows: &[SiestaRow], m: &Messages) -> String {
    let mut rows: Vec<&SiestaRow> = rows.iter().filter(|r| r.outs > 0).collect();
    if rows.is_empty() {
        return String::new();
    }
    rows.sort_by(|a, b| {
        b.outs
            .cmp(&a.outs)
            .then_with(|| fold(&a.name).cmp(&fold(&b.name)))
    });
    let mut s = m.t("siesta_list", &[]);
    for r in rows {
        s += &format!("{} · {}\n", r.outs, esc(&r.name));
    }
    s
}

/// The ISO date `iso` written with the messages' day and month names, or `iso` itself if it
/// does not parse.
fn written_date(iso: &str, m: &Messages) -> String {
    let parsed = NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M"));
    match parsed {
        Ok(dt) => m.t(
            "date",
            &[
                (
                    "weekday",
                    &m.t(
                        &format!("weekday.{}", dt.weekday().num_days_from_monday()),
                        &[],
                    ),
                ),
                ("day", &dt.day().to_string()),
                ("month", &m.t(&format!("month.{}", dt.month()), &[])),
                ("time", &dt.format("%H:%M").to_string()),
            ],
        ),
        Err(_) => iso.to_string(),
    }
}

/// Lowercase without accents, for matching and sorting names.
pub fn fold(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

/// `s` with HTML's special characters escaped.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn writes_dates_in_the_clubs_language() {
        let (es, en) = (
            Messages::load(TABLES, "es", Path::new("none")),
            Messages::load(TABLES, "en", Path::new("none")),
        );
        assert_eq!(
            written_date("2026-11-18T20:00:00", &es),
            "miércoles 18 de noviembre, 20:00"
        );
        assert_eq!(
            written_date("2028-02-29T21:30", &es),
            "martes 29 de febrero, 21:30"
        );
        assert_eq!(
            written_date("2026-11-18T20:00:00", &en),
            "Wednesday 18 November, 20:00"
        );
        assert_eq!(written_date("not a date", &en), "not a date");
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

    #[test]
    fn escapes_html_in_names() {
        assert_eq!(esc("Tom & <Jerry>"), "Tom &amp; &lt;Jerry&gt;");
        assert_eq!(to_plain("<b>A &amp; B</b>"), "A & B");
    }
}
