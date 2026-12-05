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

//! The callup messages, in Telegram MarkdownV2, and their join/leave buttons.

use std::collections::HashMap;

use chrono::Locale;
use pyball_client::Messages;
use serde_json::{Value, json};

use crate::api::{Match, Meetup, Team};
use crate::dates;
use crate::sort::sort_names;

/// The messages' tables, by the language or locale they are for.
pub const TABLES: &[(&str, &str)] = &[
    ("en", include_str!("lang/en.json")),
    ("es", include_str!("lang/es.json")),
    ("es_ES", include_str!("lang/es_ES.json")),
];

/// What a button does.
pub const ACTIONS: [&str; 4] = ["join", "leave", "join_sub", "leave_sub"];

/// The club's messages and how it writes dates.
pub struct Formatter {
    /// The messages, in the club's language.
    pub messages: Messages,
    /// `display_date_format`.
    pub date_format: String,
    /// The language of its day and month names.
    pub locale: Locale,
}

impl Formatter {
    /// The message `key` with its `params`.
    pub fn t(&self, key: &str, params: &[(&str, &str)]) -> String {
        self.messages.t(key, params)
    }

    /// `date` (as PyBall writes it) for people.
    pub fn display(&self, date: &str) -> String {
        dates::display(date, &self.date_format, self.locale)
    }

    /// The regulars callup.
    ///
    /// Before teams it lists the players by name; with teams, each team and its latest
    /// score; once closed, the result `summary` the core builds.
    pub fn main_message(
        &self,
        meetup: &Meetup,
        names: &HashMap<String, String>,
        summary: &str,
    ) -> String {
        if meetup.closed {
            return escape_summary(summary);
        }
        let mut lines = self.header(meetup);
        lines.push(String::new());
        let Some(teams) = &meetup.teams else {
            let (count, capacity) = (meetup.players.len(), meetup.capacity);
            let (count, capacity) = (count.to_string(), capacity.to_string());
            lines.push(self.t("players", &[("count", &count), ("capacity", &capacity)]));
            lines.extend(bullets(sorted(
                meetup.players.iter().map(|p| name(names, p, "")),
            )));
            return lines.join("\n");
        };
        lines.push(self.t("teams", &[]));
        for team in teams {
            let display = escape(&self.messages.color(&team.color));
            let score = latest_score(team, &meetup.matches);
            let key = if score.is_some() {
                "team_scored"
            } else {
                "team_unscored"
            };
            let score = score.map(|s| s.to_string()).unwrap_or_default();
            let params = [
                ("emoji", team.emoji.as_str()),
                ("display", &display),
                ("score", &score),
            ];
            lines.push(self.t(key, &params));
            lines.extend(bullets(sorted(
                team.players.iter().map(|p| name(names, p, "")),
            )));
        }
        lines.join("\n")
    }

    /// The substitutes callup: only the substitutes, by team once there are teams.
    pub fn subs_message(
        &self,
        meetup: &Meetup,
        names: &HashMap<String, String>,
        groups: &HashMap<String, String>,
    ) -> String {
        if meetup.closed {
            return self.t("match_finished", &[]);
        }
        let unknown = self.t("unknown", &[]);
        let subs: Vec<&String> = meetup
            .players
            .iter()
            .filter(|p| groups.get(*p).map_or("regular", String::as_str) != "regular")
            .collect();
        let mut lines = self.header(meetup);
        lines.push(String::new());
        let count = meetup.players.len().to_string();

        if let (Some(teams), false) = (&meetup.teams, subs.is_empty()) {
            // A substitute on no team is shown under the last one.
            let team_of =
                |player: &String| teams.iter().position(|team| team.players.contains(player));
            let mut by_team: Vec<(Option<usize>, Vec<String>)> = vec![];
            for player in subs {
                let (index, name) = (team_of(player), name(names, player, &unknown));
                match by_team.iter_mut().find(|(i, _)| *i == index) {
                    Some((_, members)) => members.push(name),
                    None => by_team.push((index, vec![name])),
                }
            }
            by_team.sort_by_key(|(index, _)| *index);
            lines.push(self.t("signed_up", &[("count", &count)]));
            lines.push(String::new());
            for (index, mut members) in by_team {
                let team = &teams[index.unwrap_or(teams.len() - 1)];
                members.sort();
                let joined: Vec<String> = members.iter().map(|m| format!("`{m}`")).collect();
                let color = escape(&self.messages.color(&team.color));
                lines.push(format!("{} *{color}:* {}", team.emoji, joined.join(", ")));
            }
            return lines.join("\n");
        }

        let listed: Vec<String> = sorted(subs.iter().map(|p| name(names, p, &unknown)))
            .into_iter()
            .map(|name| format!("`{name}`"))
            .collect();
        if !meetup.substitute_search && meetup.players.len() >= meetup.capacity {
            lines.push(self.t("full", &[("count", &count)]));
            if listed.is_empty() {
                return lines.join("\n");
            }
        } else if !meetup.substitute_search {
            lines.push(self.t("signed_up", &[("count", &count)]));
        } else {
            let capacity = meetup.capacity.to_string();
            lines.push(self.t(
                "signed_up_capacity",
                &[("count", &count), ("capacity", &capacity)],
            ));
        }
        lines.push(String::new());
        if listed.is_empty() {
            lines.push(self.t("no_substitutes", &[]));
        } else {
            lines.push(self.t("substitutes", &[("count", &listed.len().to_string())]));
            lines.extend(listed.iter().map(|name| format!("  \\- {name}")));
        }
        lines.join("\n")
    }

    /// The join/leave buttons of the regulars callup.
    pub fn main_keyboard(&self, date: &str) -> Value {
        self.keyboard("join", "leave", date)
    }

    /// The join/leave buttons of the substitutes callup.
    pub fn subs_keyboard(&self, date: &str) -> Value {
        self.keyboard("join_sub", "leave_sub", date)
    }

    /// An inline keyboard of a green `join` and a red `leave` button for the meetup `date`.
    fn keyboard(&self, join: &str, leave: &str, date: &str) -> Value {
        let stamp = dates::stamp(date);
        json!({ "inline_keyboard": [[
            {
                "text": self.t("button_join", &[]),
                "style": "success",
                "callback_data": format!("{join}:{stamp}"),
            },
            {
                "text": self.t("button_leave", &[]),
                "style": "danger",
                "callback_data": format!("{leave}:{stamp}"),
            },
        ]] })
    }

    /// The date and place lines every callup starts with.
    fn header(&self, meetup: &Meetup) -> Vec<String> {
        let date = self.display(&meetup.date);
        let mut lines = vec![self.t("header_callup", &[("date", &date)])];
        if !meetup.location.is_empty() {
            let location = escape(&meetup.location);
            lines.push(self.t("header_place", &[("location", &location)]));
        }
        lines
    }
}

/// Escape a core result summary for MarkdownV2, keeping its *bold* spans bold.
pub fn escape_summary(summary: &str) -> String {
    summary.split('*').map(escape).collect::<Vec<_>>().join("*")
}

/// The (action, meetup date) of a button, `None` if it is not one of ours.
pub fn parse_callback_data(data: &str) -> Option<(&str, &str)> {
    let (action, date) = data.split_once(':')?;
    ACTIONS.contains(&action).then_some((action, date))
}

/// The name of the player `id`, or `missing`.
fn name(names: &HashMap<String, String>, id: &str, missing: &str) -> String {
    names.get(id).map_or(missing, String::as_str).to_owned()
}

/// `names` sorted the way the club's language does.
fn sorted(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = names.collect();
    sort_names(&mut names);
    names
}

/// The bullet lines of a list of names.
fn bullets(names: Vec<String>) -> impl Iterator<Item = String> {
    names.into_iter().map(|name| format!("  \\- `{name}`"))
}

/// `text` escaped for MarkdownV2.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "_*[]()~`>#+=|{}.!\\-".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The team's score in its latest finished match, `None` if it has not played.
fn latest_score(team: &Team, matches: &[Match]) -> Option<u32> {
    matches.iter().rev().find_map(|m| {
        let side = m.teams.iter().position(|t| *t == team.name)?;
        m.score.as_ref()?.get(side).copied()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LUIS: &str = "11111111-1111-4111-8111-111111111111";
    const SUB: &str = "22222222-2222-4222-8222-222222222222";

    fn formatter() -> Formatter {
        Formatter {
            messages: Messages::load(TABLES, "es", std::path::Path::new("none")),
            date_format: "%Y-%m-%d %H:%M".into(),
            locale: Locale::POSIX,
        }
    }

    fn names() -> HashMap<String, String> {
        [(LUIS, "Luis"), (SUB, "Manu (Sub)")]
            .map(|(id, name)| (id.to_owned(), name.to_owned()))
            .into()
    }

    fn groups() -> HashMap<String, String> {
        [(LUIS, "regular"), (SUB, "substitute")]
            .map(|(id, group)| (id.to_owned(), group.to_owned()))
            .into()
    }

    fn meetup() -> Meetup {
        Meetup {
            id: "m1".into(),
            date: "2026-11-25T20:00:00".into(),
            location: "Campo".into(),
            capacity: 10,
            substitute_search: false,
            players: vec![LUIS.into()],
            teams: None,
            matches: vec![],
            closed: false,
        }
    }

    fn with_teams(score: Option<Vec<u32>>) -> Meetup {
        let team = |name: &str, color: &str, emoji: &str, player: &str| Team {
            name: name.into(),
            color: color.into(),
            emoji: emoji.into(),
            players: vec![player.into()],
        };
        Meetup {
            players: vec![LUIS.into(), SUB.into()],
            teams: Some(vec![
                team("A", "white", "⚪", LUIS),
                team("B", "yellow", "🟡", SUB),
            ]),
            matches: score
                .map(|score| Match {
                    teams: vec!["A".into(), "B".into()],
                    score: Some(score),
                })
                .into_iter()
                .collect(),
            ..meetup()
        }
    }

    #[test]
    fn open_meetup_lists_the_players() {
        let m = Meetup {
            location: "Campo (Norte)".into(),
            ..meetup()
        };
        assert_eq!(
            formatter().main_message(&m, &names(), ""),
            "📅 *Convocatoria:* `2026-11-25 20:00`\n\
             📍 *Lugar:* Campo \\(Norte\\)\n\n\
             *Jugadores \\(1/10\\):*\n  \\- `Luis`"
        );
    }

    #[test]
    fn teams_show_their_club_color_and_latest_score() {
        let f = formatter();
        let text = f.main_message(&with_teams(None), &names(), "");
        assert!(text.contains("⚪ *Blanco:*"), "{text}");
        let text = f.main_message(&with_teams(Some(vec![2, 1])), &names(), "");
        assert!(text.contains("⚪ Equipo *Blanco \\(2\\):*"), "{text}");
        assert!(text.contains("🟡 Equipo *Amarillo \\(1\\):*"), "{text}");
    }

    #[test]
    fn closed_meetup_shows_the_core_summary_escaped() {
        let closed = Meetup {
            closed: true,
            ..meetup()
        };
        let text = formatter().main_message(&closed, &names(), "⚪ *White - 2*\nAna.");
        assert_eq!(text, "⚪ *White \\- 2*\nAna\\.");
        assert_eq!(escape_summary("*A:* (x)"), "*A:* \\(x\\)");
    }

    #[test]
    fn substitutes_message_follows_the_search() {
        let f = formatter();
        let searching = Meetup {
            players: vec![LUIS.into(), SUB.into()],
            substitute_search: true,
            ..meetup()
        };
        let text = f.subs_message(&searching, &names(), &groups());
        assert!(text.contains("Jugadores apuntados 2/10"), "{text}");
        assert!(
            text.contains("*Suplentes \\(1\\):*\n  \\- `Manu (Sub)`"),
            "{text}"
        );

        let full = Meetup {
            players: vec![LUIS.into(); 10],
            ..meetup()
        };
        let text = f.subs_message(&full, &names(), &groups());
        assert!(text.ends_with("✅ *Completo* \\(10 jugadores\\)"), "{text}");

        let text = f.subs_message(&with_teams(None), &names(), &groups());
        assert!(text.contains("🟡 *Amarillo:* `Manu (Sub)`"), "{text}");
        let closed = Meetup {
            closed: true,
            ..meetup()
        };
        assert_eq!(
            f.subs_message(&closed, &names(), &groups()),
            "*Partido terminado*"
        );
    }

    #[test]
    fn a_substitute_on_no_team_is_shown_under_the_last_one() {
        let mut m = with_teams(None);
        m.teams.as_mut().unwrap()[1].players.clear();
        let text = formatter().subs_message(&m, &names(), &groups());
        assert!(text.contains("🟡 *Amarillo:* `Manu (Sub)`"), "{text}");
    }

    #[test]
    fn buttons_are_green_and_red_and_carry_the_date() {
        let keyboard = formatter().subs_keyboard("2026-11-25T20:00:00");
        let buttons = &keyboard["inline_keyboard"][0];
        assert_eq!(buttons[0]["callback_data"], "join_sub:2026-11-25T20:00");
        assert_eq!(buttons[0]["style"], "success");
        assert_eq!(buttons[1]["callback_data"], "leave_sub:2026-11-25T20:00");
        assert_eq!(buttons[1]["style"], "danger");
        assert_eq!(
            parse_callback_data("leave:2026-11-25T20:00"),
            Some(("leave", "2026-11-25T20:00"))
        );
        assert_eq!(parse_callback_data("drop:2026-11-25T20:00"), None);
        assert_eq!(parse_callback_data("join"), None);
    }

    #[test]
    fn the_tables_hold_the_same_keys() {
        let keys = |text: &str| -> Vec<String> {
            let table: std::collections::BTreeMap<String, String> =
                serde_json::from_str(text).unwrap();
            table.into_keys().collect()
        };
        assert_eq!(keys(TABLES[1].1), keys(TABLES[0].1));
    }
}
