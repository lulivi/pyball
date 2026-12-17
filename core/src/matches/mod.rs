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
//! Matches: reading a result as `/match` sends it, the goals it names, the summary of a
//! finished meetup to paste in a chat, and `GET /api/v1/meetups/{id}/summary`.

pub mod page;

use std::collections::HashMap;

use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use chrono::NaiveTime;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, missing};
use crate::config::Config;
use crate::data::{Goal, IsoTime, LegacyStats, Match, Meetup, Player, Team};
use crate::meetups::by_id;
use crate::messages::Messages;
use crate::players::fuzzy;
use crate::teams::winner_index;

/// The line between the matches of a summary.
const ROUND_SEPARATOR: &str = "➖➖➖➖➖➖➖➖➖➖";

/// A result as `/match` sends it: its goals and its final score.
pub struct ResultInput {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub goals: Vec<GoalInput>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub score_a: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub score_b: u32,
}

/// A goal as `/match` sends it: players by typed name, the time of day as text.
pub struct GoalInput {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub scorer: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub assistant: Option<String>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub team: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub timestamp: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub is_own_goal: bool,
}

/// The `/api/v1` match routes, for [`crate::api::router`] to serve.
pub fn routes() -> Router<ApiState> {
    Router::new().route("/meetups/{meetup_id}/summary", get(summary))
}

/// Read a `FinishMatchInput` body, or the validation error of its first problem.
pub fn result_input(body: &Map<String, Value>) -> Result<ResultInput, ApiError> {
    let goals = match body.get("events") {
        None => return Err(missing("events")),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(invalid(&json!(["events"]), "list_type")),
    };
    let goals = goals
        .iter()
        .enumerate()
        .map(|(i, goal)| goal_input(goal, i))
        .collect::<Result<_, _>>()?;
    let score = match body.get("finalScore") {
        None => return Err(missing("finalScore")),
        Some(Value::Object(score)) => score,
        Some(_) => {
            return Err(invalid(&json!(["finalScore"]), "model_attributes_type"));
        }
    };
    let side = |name: &str| -> Result<u32, ApiError> {
        let loc = json!(["finalScore", name]);
        match score.get(name) {
            None => Err(ApiError::invalid(
                json!(["body", "finalScore", name]),
                "missing",
            )),
            Some(value) => value
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| invalid(&loc, "int_type")),
        }
    };
    Ok(ResultInput {
        goals,
        score_a: side("A")?,
        score_b: side("B")?,
    })
}

/// The goals `inputs` name, their players matched among `players`; the refusal `/match`
/// shows when one cannot be read.
pub fn goals(inputs: &[GoalInput], players: &[Player]) -> Result<Vec<Goal>, ApiError> {
    inputs
        .iter()
        .map(|input| {
            let assistant = input.assistant.as_deref().filter(|a| !a.is_empty());
            if input.is_own_goal && assistant.is_some() {
                return Err(refused("own_goal_with_assistant"));
            }
            let scorer = fuzzy::match_player(&input.scorer, players)?.id;
            let assistant = match assistant {
                Some(name) if !input.is_own_goal => Some(fuzzy::match_player(name, players)?.id),
                _ => None,
            };
            let timestamp = time_of_day(&input.timestamp).ok_or_else(|| {
                refused("goal_time_invalid").with(json!({ "time": input.timestamp }))
            })?;
            Ok(Goal {
                scorer_id: scorer,
                assistant_id: assistant,
                team: input.team.clone(),
                timestamp: IsoTime(timestamp),
                is_own_goal: input.is_own_goal,
            })
        })
        .collect()
}

/// The meetup with id `meetup_id` once closed with a result, or the refusal of `/api/v1`.
pub fn finished_by_id(state: &ApiState, meetup_id: &str) -> Result<Meetup, ApiError> {
    let meetup = by_id(state, meetup_id)?;
    if !meetup.closed {
        return Err(ApiError::new(StatusCode::CONFLICT, "meetup_not_closed"));
    }
    if !meetup.has_recorded_results() {
        return Err(ApiError::new(StatusCode::CONFLICT, "meetup_has_no_result"));
    }
    Ok(meetup)
}

/// The summary of finished `meetup` to paste in a chat, headed with `label` or its date.
/// A classic shows each team's players and score, then the goals; a triangular shows each
/// team's record and players with their goals over the session, then every round.
pub fn summary_text(
    meetup: &Meetup,
    players: &[Player],
    config: &Config,
    legacy: &LegacyStats,
    label: Option<&str>,
) -> String {
    let summary = Summary {
        meetup,
        teams: meetup.teams.as_deref().unwrap_or_default(),
        names: players.iter().map(|p| (p.id, p.name.as_str())).collect(),
        messages: &config.messages,
        colors: &config.team_colors,
        emojis: config.team_emojis(),
        legacy,
    };
    let date = meetup.date.0.format("%Y-%m-%d %H:%M").to_string();
    let mut lines = vec![format!(
        "🎉 *{}: {}*",
        summary.messages.t("summary.title", &[]),
        label.unwrap_or(&date)
    )];
    if !meetup.location.is_empty() {
        lines.push(format!("📍 *{}*", meetup.location));
    }
    let triangular = summary.teams.len() == 3;
    if triangular {
        lines.extend([String::new(), summary.messages.t("summary.teams", &[])]);
        for (index, team) in summary.teams.iter().enumerate() {
            lines.push(String::new());
            lines.extend(summary.standing(team, index));
        }
    }
    lines.extend([String::new(), summary.messages.t("summary.result", &[])]);
    let mut played = false;
    for game in &meetup.matches {
        if game.result.is_none() {
            continue;
        }
        lines.push(String::new());
        if played {
            lines.extend([ROUND_SEPARATOR.to_owned(), String::new()]);
        }
        if triangular {
            lines.extend(summary.round(game));
        } else {
            lines.extend(summary.classic(game));
        }
        played = true;
    }
    lines.join("\n")
}

/// What the lines of a summary read.
struct Summary<'a> {
    /// The meetup summarized.
    meetup: &'a Meetup,
    /// Its teams.
    teams: &'a [Team],
    /// Every player's name, by id.
    names: HashMap<Uuid, &'a str>,
    /// The club's team colors.
    colors: &'a [String; 3],
    /// The emoji of each team color.
    emojis: [&'static str; 3],
    /// The assists tracked before PyBall.
    legacy: &'a LegacyStats,
    /// The club's messages.
    messages: &'a Messages,
}

/// Goals, own goals and assists per player.
#[derive(Default)]
struct Tally {
    /// Goals scored, by player.
    goals: HashMap<Uuid, usize>,
    /// Own goals scored, by player.
    own_goals: HashMap<Uuid, usize>,
    /// Assists given, by player.
    assists: HashMap<Uuid, usize>,
}

impl Summary<'_> {
    /// A classic match: each team's score and players, then its goals.
    fn classic(&self, game: &Match) -> Vec<String> {
        let result = game.result.as_ref().unwrap();
        let mut tally = Tally::of(&result.events);
        let ids: Vec<Uuid> = game
            .teams_playing
            .iter()
            .flat_map(|name| self.team(name).players.clone())
            .collect();
        self.add_legacy(&mut tally, &ids);
        let mut lines = vec![];
        for (i, name) in game.teams_playing.iter().enumerate() {
            if i > 0 {
                lines.push(String::new());
            }
            let score = if i == 0 {
                result.score_a
            } else {
                result.score_b
            };
            lines.push(self.score_header(name, score));
            let team = self.team(name);
            lines.extend(team.players.iter().map(|id| self.player(*id, &tally, team)));
        }
        if !result.events.is_empty() {
            lines.extend([String::new(), self.messages.t("summary.goals", &[])]);
            lines.extend(self.goals(&result.events));
        }
        lines
    }

    /// A triangular round: the two scores, then its goals.
    fn round(&self, game: &Match) -> Vec<String> {
        let result = game.result.as_ref().unwrap();
        let mut lines = vec![];
        for (i, name) in game.teams_playing.iter().enumerate() {
            if i > 0 {
                lines.push(String::new());
            }
            let score = if i == 0 {
                result.score_a
            } else {
                result.score_b
            };
            lines.push(self.score_header(name, score));
        }
        if !result.events.is_empty() {
            lines.push(String::new());
            lines.extend(self.goals(&result.events));
        }
        lines
    }

    /// A triangular team's wins, draws and losses, then its players with their goals over
    /// the session.
    fn standing(&self, team: &Team, index: usize) -> Vec<String> {
        let (mut wins, mut draws, mut losses) = (0, 0, 0);
        for game in &self.meetup.matches {
            let Some(result) = &game.result else { continue };
            let Some(side) = game.teams_playing.iter().position(|n| *n == team.name) else {
                continue;
            };
            match winner_index(result) {
                None => draws += 1,
                Some(winner) if winner == side => wins += 1,
                Some(_) => losses += 1,
            }
        }
        let header = self.messages.t(
            "summary.record",
            &[
                ("emoji", self.emojis[index]),
                ("team", &self.color_name(index)),
                ("wins", &wins.to_string()),
                ("draws", &draws.to_string()),
                ("losses", &losses.to_string()),
            ],
        );
        let goals: Vec<Goal> = self
            .meetup
            .matches
            .iter()
            .filter_map(|m| m.result.as_ref())
            .flat_map(|r| r.events.clone())
            .collect();
        let mut tally = Tally::of(&goals);
        self.add_legacy(&mut tally, &team.players);
        let mut lines = vec![header];
        lines.extend(team.players.iter().map(|id| self.player(*id, &tally, team)));
        lines
    }

    /// The name of team `index`'s club color in the club's language, capitalized.
    fn color_name(&self, index: usize) -> String {
        crate::meetups::page::capitalize(&self.messages.color(&self.colors[index]))
    }

    /// The bold "{emoji} {Name} - {score}" of team `name`, in its club color.
    fn score_header(&self, name: &str, score: u32) -> String {
        let index = self.teams.iter().position(|t| t.name == name).unwrap_or(0);
        let color = self.color_name(index);
        format!("{} *{color} - {score}*", self.emojis[index])
    }

    /// A player's line: their name after 🧤 in goal, then a mark per goal, own goal and
    /// assist.
    fn player(&self, id: Uuid, tally: &Tally, team: &Team) -> String {
        let count = |map: &HashMap<Uuid, usize>| map.get(&id).copied().unwrap_or(0);
        let marks = "⚽".repeat(count(&tally.goals))
            + &"🥅".repeat(count(&tally.own_goals))
            + &"🅰️".repeat(count(&tally.assists));
        let prefix = if team.goalkeeper == Some(id) {
            "🧤 "
        } else {
            ""
        };
        let name = self.name(id);
        if marks.is_empty() {
            format!("{prefix}{name}")
        } else {
            format!("{prefix}{name} {marks}")
        }
    }

    /// A line per goal, in order: its minute, scorer and assistant or own goal.
    fn goals(&self, goals: &[Goal]) -> Vec<String> {
        goals
            .iter()
            .map(|goal| {
                let minute = goal.timestamp.0.format("%M");
                let scorer = self.name(goal.scorer_id);
                match goal.assistant_id {
                    _ if goal.is_own_goal => {
                        format!(
                            "  - 🥅 {minute}' {scorer} {}",
                            self.messages.t("summary.own_goal", &[])
                        )
                    }
                    Some(assistant) => {
                        let assistant = self
                            .messages
                            .t("summary.assist", &[("name", &self.name(assistant))]);
                        format!("  - ⚽ {minute}' {scorer} {assistant}")
                    }
                    None => format!("  - ⚽ {minute}' {scorer}"),
                }
            })
            .collect()
    }

    /// The assists tracked before PyBall for this match, for each of `ids` with none
    /// recorded.
    fn add_legacy(&self, tally: &mut Tally, ids: &[Uuid]) {
        for id in ids {
            if tally.assists.get(id).copied().unwrap_or(0) == 0 {
                let legacy = self.legacy.assists_at(&id.to_string(), self.meetup.date.0);
                if legacy > 0 {
                    tally.assists.insert(*id, legacy as usize);
                }
            }
        }
    }

    /// The team named `name`.
    fn team(&self, name: &str) -> &Team {
        self.teams.iter().find(|t| t.name == name).expect("a team")
    }

    /// The name of the player `id`, or the id itself when unknown.
    fn name(&self, id: Uuid) -> String {
        self.names
            .get(&id)
            .map_or_else(|| id.to_string(), |name| (*name).to_owned())
    }
}

impl Tally {
    /// The tally of `goals`.
    fn of(goals: &[Goal]) -> Self {
        let mut tally = Self::default();
        for goal in goals {
            if goal.is_own_goal {
                *tally.own_goals.entry(goal.scorer_id).or_default() += 1;
            } else {
                *tally.goals.entry(goal.scorer_id).or_default() += 1;
                if let Some(assistant) = goal.assistant_id {
                    *tally.assists.entry(assistant).or_default() += 1;
                }
            }
        }
        tally
    }
}

/// The summary of a closed meetup, the one `/manage` copies.
async fn summary(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let meetup = finished_by_id(&state, &meetup_id)?;
    let (players, legacy) = (state.data.players()?, state.data.legacy_stats()?);
    let text = summary_text(&meetup, &players, &state.config, &legacy, None);
    Ok(Json(json!({ "text": text })))
}

/// A time of day in ISO 8601: hours, minutes, seconds and a fraction, the later ones
/// optional.
fn time_of_day(text: &str) -> Option<NaiveTime> {
    if text.len() == 2 {
        return NaiveTime::from_hms_opt(text.parse().ok()?, 0, 0);
    }
    ["%H:%M:%S%.f", "%H:%M"]
        .iter()
        .find_map(|format| NaiveTime::parse_from_str(text, format).ok())
}

/// Goal `i` of a body's `events`.
fn goal_input(goal: &Value, i: usize) -> Result<GoalInput, ApiError> {
    let Some(goal) = goal.as_object() else {
        return Err(invalid(&json!(["events", i]), "model_attributes_type"));
    };
    let field = |name: &str| string(goal.get(name), &["events", &i.to_string(), name]);
    let required = |name: &str| {
        field(name)?.ok_or_else(|| ApiError::invalid(json!(["body", "events", i, name]), "missing"))
    };
    if !goal.contains_key("assistant") {
        let loc = json!(["body", "events", i, "assistant"]);
        return Err(ApiError::invalid(loc, "missing"));
    }
    let is_own_goal = match goal.get("is_own_goal") {
        None => false,
        Some(Value::Bool(own)) => *own,
        Some(_) => {
            let loc = json!(["events", i, "is_own_goal"]);
            return Err(invalid(&loc, "bool_type"));
        }
    };
    Ok(GoalInput {
        scorer: required("scorer")?,
        assistant: field("assistant")?,
        team: required("team")?,
        timestamp: required("timestamp")?,
        is_own_goal,
    })
}

/// String field `value` at `loc` under the body, `None` when missing or null.
fn string(value: Option<&Value>, loc: &[&str]) -> Result<Option<String>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(invalid(&json!(loc), "string_type")),
    }
}

/// The 422 `code` for a goal that cannot be read.
fn refused(code: &'static str) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code)
}

/// The 422 for field `loc` of a goal that is `kind` of wrong.
fn invalid(loc: &Value, kind: &str) -> ApiError {
    let mut full = vec![json!("body")];
    full.extend(loc.as_array().cloned().unwrap_or_default());
    ApiError::invalid(json!(full), kind)
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, NaiveDateTime};

    use super::*;
    use crate::config::tests::sample_config;
    use crate::data::{Group, IsoDateTime, LegacyAssists, LegacyPlayer, MatchResult};

    fn player(n: u128, name: &str) -> Player {
        Player {
            id: Uuid::from_u128(n),
            name: name.into(),
            group: Group::Regular,
            position: None,
            skill: None,
        }
    }

    #[test]
    fn a_result_body_of_the_wrong_shape_names_its_first_problem() {
        let score = json!({ "A": 1, "B": 0 });
        for (body, loc, kind) in [
            (
                json!({ "finalScore": score }),
                json!(["body", "events"]),
                "missing",
            ),
            (
                json!({ "events": {}, "finalScore": score }),
                json!(["body", "events"]),
                "list_type",
            ),
            (
                json!({ "events": [] }),
                json!(["body", "finalScore"]),
                "missing",
            ),
            (
                json!({ "events": [], "finalScore": 3 }),
                json!(["body", "finalScore"]),
                "model_attributes_type",
            ),
            (
                json!({ "events": [], "finalScore": { "A": 1 } }),
                json!(["body", "finalScore", "B"]),
                "missing",
            ),
            (
                json!({ "events": [], "finalScore": { "A": -1, "B": 0 } }),
                json!(["body", "finalScore", "A"]),
                "int_type",
            ),
        ] {
            let error = result_input(body.as_object().unwrap()).err().unwrap();
            assert_eq!(error.params, json!({ "loc": loc, "type": kind }), "{body}");
        }
    }

    #[test]
    fn a_classic_summary_takes_assists_tracked_before_pyball_for_its_date() {
        let date = NaiveDate::from_ymd_opt(2024, 5, 8)
            .unwrap()
            .and_hms_opt(20, 0, 0)
            .unwrap();
        let mut meetup = Meetup::new(date, String::new(), 2);
        let team = |name: &str, n: u128| Team {
            name: name.into(),
            players: vec![Uuid::from_u128(n)],
            goalkeeper: None,
        };
        meetup.teams = Some(vec![team("A", 1), team("B", 2)]);
        meetup.matches = vec![Match {
            teams_playing: ["A".into(), "B".into()],
            result: Some(MatchResult {
                score_a: 0,
                score_b: 0,
                events: vec![],
            }),
        }];
        let assists = |at: NaiveDateTime, count| LegacyAssists {
            date: IsoDateTime(at),
            count,
        };
        let mut legacy = LegacyStats::default();
        let earlier = date - chrono::Duration::days(7);
        legacy.players.insert(
            Uuid::from_u128(2).to_string(),
            LegacyPlayer {
                assists_by_match: vec![assists(earlier, 3), assists(date, 2)],
            },
        );
        let players = [player(1, "Ana"), player(2, "Bea")];
        let text = summary_text(&meetup, &players, &sample_config(), &legacy, None);
        assert_eq!(
            text,
            "🎉 *Callup: 2024-05-08 20:00*\n\n*RESULT:*\n\n⚪ *White - 0*\nAna\n\n\
             ⚫ *Black - 0*\nBea 🅰️🅰️"
        );
    }

    #[test]
    fn a_goal_time_takes_hours_minutes_and_seconds_with_a_fraction() {
        let at = |h, m, s| NaiveTime::from_hms_opt(h, m, s);
        assert_eq!(time_of_day("20"), at(20, 0, 0));
        assert_eq!(time_of_day("20:05"), at(20, 5, 0));
        assert_eq!(
            time_of_day("20:05:09.5").map(|t| t.format("%S").to_string()),
            Some("09".into())
        );
        assert_eq!(time_of_day("8 pm"), None);
    }
}
