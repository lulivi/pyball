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

use crate::api::{Event, Meetup};
use crate::telegram::Telegram;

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
}

impl Target for TelegramTarget {
    fn post(&self, event: &Event) -> Result<()> {
        self.chat
            .send_markdown(&markdown(event, &self.date_format)?)
    }
}

/// PyBall's log, when no chat is configured.
pub struct LogTarget {
    /// How lines write the meetup's date, as a `strftime` format.
    pub date_format: String,
}

impl Target for LogTarget {
    fn post(&self, event: &Event) -> Result<()> {
        let date = display_date(&event.meetup.date, &self.date_format);
        match (&event.player, event.is_substitute) {
            (Some(player), Some(sub)) => {
                let status = if sub { "suplente" } else { "titular" };
                println!("{} {date}: {} ({status})", event.kind, player.name);
            }
            _ => println!("{} {date}", event.kind),
        }
        Ok(())
    }
}

/// The MarkdownV2 message for `event`, one line built from the event alone.
pub fn markdown(event: &Event, date_format: &str) -> Result<String> {
    let date = code(&display_date(&event.meetup.date, date_format));
    let results = code(&results(&event.meetup));
    let player = || match (&event.player, event.is_substitute) {
        (Some(player), Some(sub)) => {
            Ok((code(&player.name), if sub { "suplente" } else { "titular" }))
        }
        _ => bail!("event {} ({}) has no player", event.id, event.kind),
    };
    Ok(match event.kind.as_str() {
        "meetup.created" => {
            format!("🆕 *Convocatoria creada* — nueva convocatoria para el `{date}`\\.")
        }
        "meetup.cancelled" => {
            format!("🚫 *Convocatoria cancelada* — se ha cancelado la convocatoria del `{date}`\\.")
        }
        "meetup.closed" if results.is_empty() => {
            format!("🏁 *Convocatoria cerrada* — la convocatoria del `{date}` ha finalizado\\.")
        }
        "meetup.closed" => format!(
            "🏁 *Convocatoria cerrada* — la convocatoria del `{date}` ha finalizado con \
             `{results}`\\."
        ),
        "meetup.date_changed" => match &event.previous_date {
            Some(previous) => {
                let previous = code(&display_date(previous, date_format));
                format!(
                    "📅 *Cambio de fecha* — la convocatoria del `{previous}` pasa al `{date}`\\."
                )
            }
            None => format!("📅 *Cambio de fecha* — la convocatoria pasa al `{date}`\\."),
        },
        "meetup.location_changed" => {
            let location = code(&event.meetup.location);
            format!("📍 *Cambio de lugar* — la convocatoria del `{date}` será en `{location}`\\.")
        }
        "substitute_search.opened" => {
            format!(
                "🔎 *Se buscan suplentes* — faltan jugadores para la convocatoria del `{date}`\\."
            )
        }
        "substitute_search.closed" => format!(
            "🔒 *Búsqueda de suplentes cerrada* — la convocatoria del `{date}` ya no busca \
             suplentes\\."
        ),
        "teams.set" => {
            format!("⚽ *Equipos hechos* — ya están los equipos de la convocatoria del `{date}`\\.")
        }
        "teams.dropped" => format!(
            "♻️ *Equipos deshechos* — la convocatoria del `{date}` vuelve a admitir altas y \
             bajas\\."
        ),
        "match.closed" if results.is_empty() => {
            format!("🏆 *Partido terminado* — la convocatoria del `{date}` ha terminado\\.")
        }
        "match.closed" => {
            format!(
                "🏆 *Partido terminado* — la convocatoria del `{date}` acaba con `{results}`\\."
            )
        }
        "match.edited" if results.is_empty() => {
            format!("✏️ *Resultado corregido* — en la convocatoria del `{date}`\\.")
        }
        "match.edited" => {
            format!(
                "✏️ *Resultado corregido* — la convocatoria del `{date}` queda con `{results}`\\."
            )
        }
        "player.joined" => {
            let (name, status) = player()?;
            format!(
                "✅ *Alta* — `{name}` se apunta como {status} a la convocatoria del `{date}`\\."
            )
        }
        "player.left" => {
            let (name, status) = player()?;
            format!(
                "❌ *Baja* — `{name}` se desapunta como {status} de la convocatoria del `{date}`\\."
            )
        }
        other => bail!("no activity message for {other}"),
    })
}

/// Every scored match of `meetup` as `Rojo 3-2 Azul`, comma-separated, each team by its
/// color; empty when none has a score.
fn results(meetup: &Meetup) -> String {
    let color = |name: &String| {
        let team = meetup
            .teams
            .iter()
            .flatten()
            .find(|team| &team.name == name);
        team.map_or(name.as_str(), |team| team.color.as_str())
            .to_owned()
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
            [("A", "Rojo"), ("B", "Azul"), ("C", "Verde")]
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
        markdown(event, "%Y-%m-%d %H:%M").unwrap()
    }

    fn text(kind: &str, player: Option<(&str, bool)>) -> String {
        markdown(&event(kind, player), "%Y-%m-%d %H:%M").unwrap()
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
    fn uses_the_date_format_and_rejects_what_it_cannot_write() {
        let created = event("meetup.created", None);
        assert!(markdown(&created, "%d/%m").unwrap().contains("`25/11`"));
        assert!(markdown(&event("player.joined", None), "%d").is_err());
        assert!(markdown(&event("meetup.capacity_changed", None), "%d").is_err());
        assert_eq!(display_date("not a date", "%d"), "not a date");
    }
}
