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
//! The matches `/match` plays and `/manage` reviews, over the page API `/api/matches/*`: the
//! round being played, finishing it, and the summary, goals and correction of a finished
//! match. A round's teams wear the club colors of their place among the meetup's teams.

use std::collections::HashMap;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use chrono::Datelike;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object};
use crate::data::{IsoDateTime, MatchResult, Meetup, Player};
use crate::matches::{goals, result_input, summary_text};
use crate::meetups::callup::month_name;
use crate::meetups::page::{capitalize, conflict, invalid, minute, not_found};
use crate::meetups::record;
use crate::players::name_order;

/// The name shown for a player no longer in `players.json`.
const UNKNOWN_PLAYER: &str = "(desconocido)";

/// The match routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/matches/active", get(active))
        .route("/api/matches/{date}/result", post(finish).put(edit))
        .route("/api/matches/{date}/summary", get(summary))
        .route("/api/matches/{date}/events", get(events))
        .with_state(state)
}

/// The round being played in the latest open meetup with teams.
async fn active(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let meetups = state.data.meetups()?;
    let meetup = meetups
        .iter()
        .filter(|m| !m.closed && m.teams.is_some())
        .max_by_key(|m| m.date)
        .ok_or_else(no_active)?;
    let round = meetup.current_match().ok_or_else(no_active)?;
    let players = state.data.players()?;
    let mut reply = Map::new();
    reply.insert("date".into(), json!(minute(meetup.date.0)));
    reply.extend(teams(&state, meetup, &round.teams_playing, &players));
    Ok(Json(Value::Object(reply)))
}

/// Record the result of the round being played: a classic closes its meetup, a triangular
/// opens its next round, answered in `next_round`.
async fn finish(
    State(state): State<ApiState>,
    Path(date_text): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let input = result_input(&json_object(&body)?)?;
    let date = IsoDateTime::parse(&date_text)
        .ok_or_else(|| invalid("Invalid date format. Use ISO format: YYYY-MM-DDTHH:MM"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date.0)?.ok_or_else(no_meetup)?;
    if meetup.closed {
        return Err(conflict("Match already closed"));
    }
    let players = state.data.players()?;
    let events = goals(&input.goals, &players).map_err(|e| invalid(&e))?;
    if meetup.current_match().is_none() {
        return Err(invalid("No pending match to record a result for"));
    }
    let result = MatchResult {
        score_a: input.score_a,
        score_b: input.score_b,
        events,
    };
    meetup.matches.last_mut().unwrap().result = Some(result);
    let mut reply = json!({
        "meetup_date": date_text, "score_a": input.score_a, "score_b": input.score_b,
    });
    if meetup.teams.as_ref().is_some_and(|t| t.len() == 3) {
        let next = meetup.next_round(&mut rand::rng());
        reply["next_round"] = Value::Object(teams(&state, &meetup, &next, &players));
        meetup.matches.push(crate::data::Match {
            teams_playing: next,
            result: None,
        });
        state.data.save_meetup(&meetup)?;
    } else {
        meetup.close();
        state.data.save_meetup(&meetup)?;
        record(&state, "match.closed", &meetup, Map::new())?;
    }
    Ok(Json(reply))
}

/// The summary of a finished match to paste in a chat, with its date's label.
async fn summary(
    State(state): State<ApiState>,
    Path(date): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let meetup = finished(&state, &date)?;
    let (players, legacy) = (state.data.players()?, state.data.legacy_stats()?);
    let message = summary_text(&meetup, &players, &state.config, &legacy, None);
    let day = meetup.date.0;
    let month = capitalize(month_name(day.month(), &state.config.locale));
    let label = format!("{} {month}", day.day());
    Ok(Json(json!({ "date_label": label, "message": message })))
}

/// The goals of a finished meetup's last match, newest first.
async fn events(
    State(state): State<ApiState>,
    Path(date): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let meetup = finished(&state, &date)?;
    let last = meetup.matches.last().unwrap();
    let players = state.data.players()?;
    let names: HashMap<Uuid, &str> = players.iter().map(|p| (p.id, p.name.as_str())).collect();
    let name = |id: &Uuid| names.get(id).copied().unwrap_or(UNKNOWN_PLAYER);
    let goals: Vec<Value> = last
        .result
        .iter()
        .flat_map(|r| r.events.iter().rev())
        .map(|goal| {
            json!({
                "scorer": name(&goal.scorer_id), "assistant": goal.assistant_id.as_ref().map(name),
                "team": goal.team, "timestamp": goal.timestamp.0.format("%H:%M").to_string(),
                "is_own_goal": goal.is_own_goal,
            })
        })
        .collect();
    let mut reply = Map::new();
    reply.insert("date".into(), json!(minute(meetup.date.0)));
    reply.extend(teams(&state, &meetup, &last.teams_playing, &players));
    reply.insert("events".into(), json!(goals));
    Ok(Json(Value::Object(reply)))
}

/// Replace the result of a closed meetup's last match and record the correction.
async fn edit(
    State(state): State<ApiState>,
    Path(date): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let input = result_input(&json_object(&body)?)?;
    let at = IsoDateTime::parse(&date).ok_or_else(|| invalid("Invalid date format"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(at.0)?.ok_or_else(no_meetup)?;
    if !meetup.closed {
        return Err(conflict(
            "Match is not closed; use POST /api/matches/{date}/result instead",
        ));
    }
    if meetup.teams.is_none() {
        return Err(invalid("Cannot set result without teams"));
    }
    if meetup.matches.is_empty() {
        return Err(invalid("Cannot set result without a match"));
    }
    let players = state.data.players()?;
    let events = goals(&input.goals, &players).map_err(|e| invalid(&e))?;
    meetup.matches.last_mut().unwrap().result = Some(MatchResult {
        score_a: input.score_a,
        score_b: input.score_b,
        events,
    });
    state.data.save_meetup(&meetup)?;
    record(&state, "match.edited", &meetup, Map::new())?;
    Ok(Json(json!({
        "meetup_date": date, "score_a": input.score_a, "score_b": input.score_b,
    })))
}

/// The meetup at `date` once closed with a result, or the page's refusal.
pub fn finished(state: &ApiState, date: &str) -> Result<Meetup, ApiError> {
    let date = IsoDateTime::parse(date).ok_or_else(|| invalid("Invalid date format"))?;
    let meetup = state.data.meetup_at(date.0)?.ok_or_else(no_meetup)?;
    if !meetup.closed {
        return Err(conflict("Match not finished yet"));
    }
    if !meetup.has_recorded_results() {
        return Err(conflict("Match has no result"));
    }
    Ok(meetup)
}

/// The two teams `playing`, as A and B: their players in name order and the club color
/// of their place among `meetup`'s teams.
fn teams(
    state: &ApiState,
    meetup: &Meetup,
    playing: &[String; 2],
    players: &[Player],
) -> Map<String, Value> {
    let config = &state.config;
    let hex = config.team_hex();
    let all = meetup.teams.as_deref().unwrap_or_default();
    let index = |name: &str| all.iter().position(|t| t.name == name).unwrap_or(0);
    let names: HashMap<Uuid, &str> = players.iter().map(|p| (p.id, p.name.as_str())).collect();
    let roster = |i: usize| {
        let mut roster: Vec<&str> = all[i]
            .players
            .iter()
            .map(|id| names.get(id).copied().unwrap_or(UNKNOWN_PLAYER))
            .collect();
        roster.sort_by_key(|name| name_order(name));
        roster
    };
    let (a, b) = (index(&playing[0]), index(&playing[1]));
    let fields = json!({
        "teamA": roster(a), "teamB": roster(b),
        "nameA": capitalize(&config.team_colors[a]), "nameB": capitalize(&config.team_colors[b]),
        "colorA": hex[a].0, "colorB": hex[b].0, "colorTextA": hex[a].1, "colorTextB": hex[b].1,
    });
    let Value::Object(fields) = fields else {
        unreachable!()
    };
    fields
}

/// The 404 for a meetup that is not found.
fn no_meetup() -> ApiError {
    not_found("Meetup not found")
}

/// The 404 when no match is being played.
fn no_active() -> ApiError {
    not_found("No active match found")
}
