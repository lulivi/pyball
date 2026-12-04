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

//! Where the activity feed is posted. Each target writes the event in its own format.

use anyhow::{Result, bail};
use chrono::NaiveDateTime;
use pyball_client::Messages;

use crate::api::{Event, Meetup};
use crate::telegram::Telegram;

/// The tables of `lang/`, by the locale or language they are for.
pub const TABLES: &[(&str, &str)] = &[
    ("en", include_str!("lang/en.json")),
    ("es", include_str!("lang/es.json")),
    ("es_ES", include_str!("lang/es_ES.json")),
];

/// The event types in the activity feed; the rest of the stream, a capacity change or a
/// roster replaced as a whole, is skipped.
pub const FEED: &[&str] = &[
    "player.joined",
    "player.left",
    "meetup.created",
    "meetup.date_changed",
    "meetup.location_changed",
    "meetup.cancelled",
    "meetup.closed",
    "substitute_search.opened",
    "substitute_search.closed",
    "teams.set",
    "teams.dropped",
    "match.closed",
    "match.edited",
];

/// Somewhere the activity feed is posted.
pub trait Target {
    /// Post one event of the [`FEED`]; an error leaves it to be posted again.
    fn post(&self, event: &Event) -> Result<()>;
}

/// A Telegram chat, in MarkdownV2.
pub struct TelegramTarget {
    /// The chat posted to.
    pub chat: Telegram,
    /// How messages write the meetup's date, as a `strftime` format.
    pub date_format: String,
    /// The messages, in the club's language.
    pub messages: Messages,
}

impl Target for TelegramTarget {
    fn post(&self, event: &Event) -> Result<()> {
        self.chat
            .send_markdown(&markdown(event, &self.date_format, &self.messages)?)
    }
}

/// PyBall's log, when no chat is configured.
pub struct LogTarget {
    /// How lines write the meetup's date, as a `strftime` format.
    pub date_format: String,
    /// The messages, in the club's language.
    pub messages: Messages,
}

impl Target for LogTarget {
    fn post(&self, event: &Event) -> Result<()> {
        let date = display_date(&event.meetup.date, &self.date_format);
        match player(event, &self.messages) {
            Ok((name, status)) => println!("{} {date}: {name} ({status})", event.kind),
            Err(_) => println!("{} {date}", event.kind),
        }
        Ok(())
    }
}

/// The MarkdownV2 message for `event`, one line built from the event alone.
pub fn markdown(event: &Event, date_format: &str, m: &Messages) -> Result<String> {
    let date = code(&display_date(&event.meetup.date, date_format));
    let results = code(&results(&event.meetup, m));
    let with_results = |key: &str| match results.is_empty() {
        true => m.t(key, &[("date", &date)]),
        false => m.t(
            &format!("{key}_with_results"),
            &[("date", &date), ("results", &results)],
        ),
    };
    Ok(match event.kind.as_str() {
        "meetup.created"
        | "meetup.cancelled"
        | "substitute_search.opened"
        | "substitute_search.closed"
        | "teams.set"
        | "teams.dropped" => m.t(&event.kind, &[("date", &date)]),
        "meetup.closed" | "match.closed" | "match.edited" => with_results(&event.kind),
        "meetup.date_changed" => match &event.previous_date {
            Some(previous) => {
                let previous = code(&display_date(previous, date_format));
                m.t(&event.kind, &[("date", &date), ("previous", &previous)])
            }
            None => m.t("meetup.date_changed_unknown", &[("date", &date)]),
        },
        "meetup.location_changed" => {
            let location = code(&event.meetup.location);
            m.t(&event.kind, &[("date", &date), ("location", &location)])
        }
        "player.joined" | "player.left" => {
            let (name, status) = player(event, m)?;
            m.t(
                &event.kind,
                &[("date", &date), ("name", &code(&name)), ("status", &status)],
            )
        }
        other => bail!("no activity message for {other}"),
    })
}

/// The name of the player of a join or leave `event` and how they signed up.
fn player(event: &Event, m: &Messages) -> Result<(String, String)> {
    match (&event.player, event.is_substitute) {
        (Some(player), Some(sub)) => Ok((
            player.name.clone(),
            m.t(
                if sub {
                    "status_substitute"
                } else {
                    "status_regular"
                },
                &[],
            ),
        )),
        _ => bail!("event {} ({}) has no player", event.id, event.kind),
    }
}

/// Every scored match of `meetup` as `Red 3-2 Blue`, comma-separated, each team by its
/// color in the club's language; empty when none has a score.
fn results(meetup: &Meetup, m: &Messages) -> String {
    let color = |name: &String| {
        let team = meetup
            .teams
            .iter()
            .flatten()
            .find(|team| &team.name == name);
        m.color(team.map_or(name.as_str(), |team| team.color.as_str()))
    };
    meetup
        .matches
        .iter()
        .filter_map(|m| match (&m.teams[..], m.score.as_deref()) {
            ([a, b], Some([x, y])) => Some(format!("{} {x}-{y} {}", color(a), color(b))),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// `date` in `format`, or as PyBall sent it if it is not a plain local date and time.
fn display_date(date: &str, format: &str) -> String {
    match date.parse::<NaiveDateTime>() {
        Ok(dt) => dt.format(format).to_string(),
        Err(_) => date.to_string(),
    }
}

/// Escape backslash and backtick so text is safe inside a MarkdownV2 code span.
fn code(text: &str) -> String {
    text.replace('\\', "\\\\").replace('`', "\\`")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Match, Meetup, Player, Team};

    fn event(kind: &str, player: Option<(&str, bool)>) -> Event {
        Event {
            id: 1,
            kind: kind.to_string(),
            meetup: Meetup {
                date: "2026-11-25T20:00:00".to_string(),
                location: "Pista `2`".to_string(),
                ..Meetup::default()
            },
            player: player.map(|(name, _)| Player {
                name: name.to_string(),
            }),
            is_substitute: player.map(|(_, sub)| sub),
            previous_date: None,
        }
    }

    /// A triangular meetup: A-B and B-C played, A-C still being played.
    fn played(kind: &str) -> Event {
        let mut event = event(kind, None);
        event.meetup.teams = Some(
            [("A", "red"), ("B", "blue"), ("C", "green")]
                .map(|(name, color)| Team {
                    name: name.to_string(),
                    color: color.to_string(),
                })
                .to_vec(),
        );
        let game = |a: &str, b: &str, score: Option<Vec<u32>>| Match {
            teams: vec![a.to_string(), b.to_string()],
            score,
        };
        event.meetup.matches = vec![
            game("A", "B", Some(vec![3, 2])),
            game("B", "C", Some(vec![1, 1])),
            game("A", "C", None),
        ];
        event
    }

    fn written(event: &Event) -> String {
        markdown(
            event,
            "%Y-%m-%d %H:%M",
            &Messages::load(TABLES, "es", std::path::Path::new("none")),
        )
        .unwrap()
    }

    fn text(kind: &str, player: Option<(&str, bool)>) -> String {
        written(&event(kind, player))
    }

    #[test]
    fn writes_the_meetup_messages() {
        assert_eq!(
            text("meetup.created", None),
            "🆕 *Convocatoria creada* — nueva convocatoria para el `2026-11-25 20:00`\\."
        );
        assert_eq!(
            text("meetup.cancelled", None),
            "🚫 *Convocatoria cancelada* — se ha cancelado la convocatoria del \
             `2026-11-25 20:00`\\."
        );
        assert_eq!(
            text("meetup.closed", None),
            "🏁 *Convocatoria cerrada* — la convocatoria del `2026-11-25 20:00` ha finalizado\\."
        );
        assert_eq!(
            text("meetup.location_changed", None),
            "📍 *Cambio de lugar* — la convocatoria del `2026-11-25 20:00` será en \
             `Pista \\`2\\``\\."
        );
        let mut moved = event("meetup.date_changed", None);
        assert_eq!(
            written(&moved),
            "📅 *Cambio de fecha* — la convocatoria pasa al `2026-11-25 20:00`\\."
        );
        moved.previous_date = Some("2026-11-24T20:00:00".to_string());
        assert_eq!(
            written(&moved),
            "📅 *Cambio de fecha* — la convocatoria del `2026-11-24 20:00` pasa al \
             `2026-11-25 20:00`\\."
        );
    }

    #[test]
    fn writes_teams_and_substitute_searches() {
        assert_eq!(
            text("teams.set", None),
            "⚽ *Equipos hechos* — ya están los equipos de la convocatoria del \
             `2026-11-25 20:00`\\."
        );
        assert_eq!(
            text("teams.dropped", None),
            "♻️ *Equipos deshechos* — la convocatoria del `2026-11-25 20:00` vuelve a admitir \
             altas y bajas\\."
        );
        assert_eq!(
            text("substitute_search.opened", None),
            "🔎 *Se buscan suplentes* — faltan jugadores para la convocatoria del \
             `2026-11-25 20:00`\\."
        );
        assert_eq!(
            text("substitute_search.closed", None),
            "🔒 *Búsqueda de suplentes cerrada* — la convocatoria del `2026-11-25 20:00` ya no \
             busca suplentes\\."
        );
    }

    #[test]
    fn writes_every_scored_match_by_team_color() {
        assert_eq!(
            written(&played("match.closed")),
            "🏆 *Partido terminado* — la convocatoria del `2026-11-25 20:00` acaba con \
             `Rojo 3-2 Azul, Azul 1-1 Verde`\\."
        );
        assert_eq!(
            written(&played("match.edited")),
            "✏️ *Resultado corregido* — la convocatoria del `2026-11-25 20:00` queda con \
             `Rojo 3-2 Azul, Azul 1-1 Verde`\\."
        );
        assert_eq!(
            written(&played("meetup.closed")),
            "🏁 *Convocatoria cerrada* — la convocatoria del `2026-11-25 20:00` ha finalizado \
             con `Rojo 3-2 Azul, Azul 1-1 Verde`\\."
        );
    }

    #[test]
    fn writes_results_without_scores_or_teams_plainly() {
        assert_eq!(
            text("match.closed", None),
            "🏆 *Partido terminado* — la convocatoria del `2026-11-25 20:00` ha terminado\\."
        );
        assert_eq!(
            text("match.edited", None),
            "✏️ *Resultado corregido* — en la convocatoria del `2026-11-25 20:00`\\."
        );
        let mut teamless = played("match.closed");
        teamless.meetup.teams = None;
        assert!(written(&teamless).contains("`A 3-2 B, B 1-1 C`"));
    }

    #[test]
    fn writes_joins_and_leaves_with_the_player_escaped() {
        assert_eq!(
            text("player.joined", Some(("Ana", false))),
            "✅ *Alta* — `Ana` se apunta como titular a la convocatoria del \
             `2026-11-25 20:00`\\."
        );
        assert_eq!(
            text("player.left", Some(("a`b\\c", true))),
            "❌ *Baja* — `a\\`b\\\\c` se desapunta como suplente de la convocatoria del \
             `2026-11-25 20:00`\\."
        );
    }

    #[test]
    fn writes_in_the_clubs_language() {
        let m = Messages::load(TABLES, "en_US.UTF-8", std::path::Path::new("none"));
        let created = event("meetup.created", None);
        assert_eq!(
            markdown(&created, "%Y-%m-%d %H:%M", &m).unwrap(),
            "🆕 *Callup created* — new callup for `2026-11-25 20:00`\\."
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

    #[test]
    fn uses_the_date_format_and_rejects_what_it_cannot_write() {
        let m = Messages::load(TABLES, "es", std::path::Path::new("none"));
        let created = event("meetup.created", None);
        assert!(markdown(&created, "%d/%m", &m).unwrap().contains("`25/11`"));
        assert!(markdown(&event("player.joined", None), "%d", &m).is_err());
        assert!(markdown(&event("meetup.capacity_changed", None), "%d", &m).is_err());
        assert_eq!(display_date("not a date", "%d"), "not a date");
    }
}
