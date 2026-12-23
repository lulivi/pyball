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

//! The meetups `/manage` keeps, over the page API `/api/meetups/*` and `/api/callups/parse`: the active meetup and
//! the history, creating, moving, relocating, cancelling and closing a meetup, its
//! capacity and substitute search, and reading a pasted callup. Dates are written to the
//! minute, `YYYY-MM-DDTHH:MM`.

use std::collections::HashMap;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use chrono::{Local, NaiveDateTime};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing};
use crate::data::{IsoDateTime, Meetup};
use crate::meetups::callup;
use crate::meetups::{
    Refusal, active_meetup, close_search_of, create_next_meetup, record, record_search_opened,
};
use crate::players::name_order;

/// The `/api/meetups` and `/api/callups` routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/meetups", post(create))
        .route("/api/meetups/active", get(active).delete(cancel))
        .route("/api/meetups/active/close", post(close))
        .route("/api/meetups/closed", get(history))
        .route("/api/meetups/next", post(create_next))
        .route("/api/meetups/{date}", patch(update))
        .route(
            "/api/meetups/{date}/substitute-search",
            put(open_search).delete(close_search),
        )
        .route("/api/callups/parse", post(parse_callup))
        .with_state(state)
}

/// The active meetup with or without teams, or 404.
async fn active(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    active_reply(&state)
}

/// The closed meetups, newest first, each with its player count, its teams in the club
/// colors and its rounds played.
async fn history(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let players = state.data.players()?;
    let names: HashMap<Uuid, &str> = players.iter().map(|p| (p.id, p.name.as_str())).collect();
    let closed = state.data.meetups()?.into_iter().rev().filter(|m| m.closed);
    let closed: Vec<Value> = closed.map(|m| summarize(&state, &m, &names)).collect();
    Ok(Json(json!(closed)))
}

/// A closed `meetup` as the history lists it: its teams by index, and each round played
/// with the indexes of its two teams, their score and its goals in order.
fn summarize(state: &ApiState, meetup: &Meetup, names: &HashMap<Uuid, &str>) -> Value {
    let config = &state.config;
    let hex = config.team_hex();
    let all = meetup.teams.as_deref().unwrap_or_default();
    let teams: Vec<Value> = (0..all.len())
        .map(|i| {
            json!({
                "name": capitalize(&config.messages.color(&config.team_colors[i])),
                "color": hex[i].0, "colorText": hex[i].1,
            })
        })
        .collect();
    let name = |id: &Uuid| names.get(id).copied().unwrap_or(UNKNOWN_PLAYER);
    let index = |team: &str| all.iter().position(|t| t.name == team).unwrap_or(0);
    let rounds: Vec<Value> = meetup
        .matches
        .iter()
        .filter_map(|game| game.result.as_ref().map(|result| (game, result)))
        .map(|(game, result)| {
            let goals: Vec<Value> = result
                .events
                .iter()
                .map(|goal| {
                    json!({
                        "scorer": name(&goal.scorer_id),
                        "assistant": goal.assistant_id.as_ref().map(name),
                        "team": goal.team, "timestamp": goal.timestamp.0.format("%H:%M").to_string(),
                        "is_own_goal": goal.is_own_goal,
                    })
                })
                .collect();
            json!({
                "teams": game.teams_playing.each_ref().map(|t| index(t)),
                "score": [result.score_a, result.score_b], "goals": goals,
            })
        })
        .collect();
    json!({
        "date": minute(meetup.date.0), "location": meetup.location,
        "players": meetup.players.len(), "teams": teams, "rounds": rounds,
    })
}

/// Delete the active meetup, or 404/409 if none exists or it has a recorded result.
async fn cancel(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let _lock = state.data.lock_meetups();
    let meetup =
        active_meetup(state.data.meetups()?).ok_or_else(|| not_found("no_active_meetup"))?;
    if meetup.has_recorded_results() {
        return Err(conflict("meetup_has_result"));
    }
    state.data.delete_meetup(meetup.date.0)?;
    record(&state, "meetup.cancelled", &meetup, Map::new())?;
    Ok(Json(
        json!({ "status": "cancelled", "date": minute(meetup.date.0) }),
    ))
}

/// Close the active meetup, dropping a match still being played, or 404 if none exists.
async fn close(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let _lock = state.data.lock_meetups();
    let mut meetup =
        active_meetup(state.data.meetups()?).ok_or_else(|| not_found("no_active_meetup"))?;
    meetup.close();
    state.data.save_meetup(&meetup)?;
    record(&state, "meetup.closed", &meetup, Map::new())?;
    Ok(Json(
        json!({ "status": "closed", "date": minute(meetup.date.0) }),
    ))
}

/// Match a callup's players and read its date, or 422 if it holds no date.
async fn parse_callup(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let text = text(&json_object(&body)?, "text")?;
    let (titulars, reserves) = callup::players(&text, &state.data.players()?);
    let config = &state.config;
    let now = Local::now().naive_local();
    let date = callup::date(
        &text,
        &config.display_date_format,
        &config.locale,
        &config.default_hour,
        now,
    );
    let date = date.ok_or_else(|| invalid("callup_date_unreadable"))?;
    Ok(Json(json!({
        "titulars": titulars, "reserves": reserves, "date": minute(date),
    })))
}

/// Create the meetup at a date with exactly the given players, or reset an existing one's
/// roster and teams.
async fn create(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let date = text(&body, "date")?;
    let ids = match body.get("player_ids") {
        None => return Err(missing("player_ids")),
        Some(Value::Array(ids)) => ids.iter().map(Value::as_str).collect::<Option<Vec<_>>>(),
        Some(_) => None,
    };
    let ids = ids.ok_or_else(|| ApiError::invalid(json!(["body", "player_ids"]), "list_type"))?;
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let existing = state.data.meetup_at(date)?;
    let ids = ids
        .iter()
        .map(|id| {
            Uuid::parse_str(id).map_err(|_| invalid("player_id_invalid").with(json!({ "id": id })))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let config = &state.config;
    let (kind, mut meetup) = match existing {
        None => {
            let meetup = Meetup::new(date, config.location.clone(), config.meetup_capacity);
            ("meetup.created", meetup)
        }
        Some(meetup) if meetup.closed => {
            return Err(conflict("meetup_closed"));
        }
        Some(meetup) if meetup.has_recorded_results() => {
            return Err(conflict("meetup_has_result"));
        }
        Some(mut meetup) => {
            meetup.clear_teams();
            ("meetup.roster_replaced", meetup)
        }
    };
    meetup.replace_players(ids, config.meetup_capacity);
    state.data.save_meetup(&meetup)?;
    record(&state, kind, &meetup, Map::new())?;
    Ok(Json(present(&state, &meetup)?))
}

/// Create an empty meetup at the next default weekday and hour, never today.
async fn create_next(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let meetup = create_next_meetup(&state)?;
    Ok(Json(present(&state, &meetup)?))
}

/// Change any of a meetup's date, location and capacity, all of them or none, and answer
/// the meetup; moving it renames its file.
async fn update(
    State(state): State<ApiState>,
    Path(date): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let new_date = optional_text(&body, "date")?;
    let location = optional_text(&body, "location")?;
    let capacity = optional_capacity(&body)?;
    let date = page_date(&date)?;
    let new_date = new_date.as_deref().map(page_date).transpose()?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    let moved = new_date.filter(|new| *new != date);
    if moved.is_some() && meetup.closed {
        return Err(conflict("meetup_closed"));
    }
    if let Some(new) = moved
        && state.data.meetup_at(new)?.is_some()
    {
        return Err(conflict("meetup_date_taken"));
    }
    let relocated = new_location(location, &meetup)?;
    let previous_capacity = meetup.capacity;
    if let Some(capacity) = capacity {
        if capacity < 2 {
            return Err(invalid("meetup_capacity_too_low"));
        }
        let capacity = u32::try_from(capacity).unwrap_or(u32::MAX);
        meetup.set_capacity(capacity).map_err(refused)?;
    }
    if let Some(new) = moved {
        state.data.delete_meetup(date)?;
        meetup.date = IsoDateTime(new);
    }
    if let Some(location) = &relocated {
        meetup.location.clone_from(location);
    }
    state.data.save_meetup(&meetup)?;
    let moved_from = moved.map(|_| date);
    let resized = meetup.capacity != previous_capacity;
    record_update(&state, &meetup, moved_from, relocated.is_some(), resized)?;
    Ok(Json(present(&state, &meetup)?))
}

/// The trimmed `location` an update asks for, `None` when it asks for none or for the
/// current one; refused on a closed meetup or when empty.
fn new_location(location: Option<String>, meetup: &Meetup) -> Result<Option<String>, ApiError> {
    let Some(location) = location.map(|l| l.trim().to_owned()) else {
        return Ok(None);
    };
    if meetup.closed {
        return Err(conflict("meetup_closed"));
    }
    if location.is_empty() {
        return Err(invalid("meetup_location_empty"));
    }
    Ok(Some(location).filter(|l| *l != meetup.location))
}

/// Record the events of an update: the date it `moved_from`, if any, then a new location,
/// then a new capacity.
fn record_update(
    state: &ApiState,
    meetup: &Meetup,
    moved_from: Option<NaiveDateTime>,
    relocated: bool,
    resized: bool,
) -> Result<(), ApiError> {
    if let Some(date) = moved_from {
        let mut extra = Map::new();
        extra.insert("previous_date".into(), json!(IsoDateTime(date)));
        record(state, "meetup.date_changed", meetup, extra)?;
    }
    if relocated {
        record(state, "meetup.location_changed", meetup, Map::new())?;
    }
    if resized {
        record(state, "meetup.capacity_changed", meetup, Map::new())?;
    }
    Ok(())
}

/// Open a meetup's substitute search, and answer the active meetup; reopening announces
/// nothing.
async fn open_search(
    State(state): State<ApiState>,
    Path(date): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if !meetup.substitute_search {
        meetup.open_search().map_err(refused)?;
        state.data.save_meetup(&meetup)?;
        record_search_opened(&state, &meetup)?;
    }
    active_reply(&state)
}

/// Close a meetup's substitute search, and answer the active meetup; closing one that is
/// not open announces nothing.
async fn close_search(
    State(state): State<ApiState>,
    Path(date): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    close_search_of(&state, &mut meetup)?;
    active_reply(&state)
}

/// The name a roster or team shows for a player no longer in `players.json`.
pub const UNKNOWN_PLAYER: &str = "(desconocido)";

/// The active meetup, as the page API answers it.
pub fn active_reply(state: &ApiState) -> Result<Json<Value>, ApiError> {
    let meetup =
        active_meetup(state.data.meetups()?).ok_or_else(|| not_found("no_active_meetup"))?;
    Ok(Json(present(state, &meetup)?))
}

/// `meetup` as `/manage` shows it, its roster and teams in name order and its teams in the
/// club colors.
pub fn present(state: &ApiState, meetup: &Meetup) -> Result<Value, ApiError> {
    let players = state.data.players()?;
    let players: HashMap<Uuid, _> = players.into_iter().map(|p| (p.id, p)).collect();
    let name = |id: &Uuid| players.get(id).map_or(UNKNOWN_PLAYER, |p| p.name.as_str());
    let mut roster: Vec<Value> = meetup
        .players
        .iter()
        .map(|id| {
            let position = players.get(id).and_then(|p| p.position);
            json!({ "id": id, "name": name(id), "position": position })
        })
        .collect();
    roster.sort_by_key(|p| name_order(p["name"].as_str().unwrap_or_default()));
    let teams = meetup.teams.as_ref().map(|teams| {
        let config = &state.config;
        let (emojis, hex) = (config.team_emojis(), config.team_hex());
        let mut payload = Map::new();
        let fields = |payload: &mut Map<String, Value>, i: usize, letter: &str| {
            let mut names: Vec<&str> = teams[i].players.iter().map(name).collect();
            names.sort_by_key(|n| name_order(n));
            payload.insert(format!("team{letter}"), json!(names));
            payload.insert(
                format!("name{letter}"),
                json!(capitalize(&config.messages.color(&config.team_colors[i]))),
            );
            payload.insert(format!("emoji{letter}"), json!(emojis[i]));
            payload.insert(format!("color{letter}"), json!(hex[i].0));
            payload.insert(format!("colorText{letter}"), json!(hex[i].1));
            payload.insert(format!("goalkeeper{letter}"), json!(teams[i].goalkeeper));
        };
        fields(&mut payload, 0, "A");
        fields(&mut payload, 1, "B");
        let token = &config.match_token;
        let query = if token.is_empty() {
            String::new()
        } else {
            format!("?token={token}")
        };
        let url = format!("{}/match{query}", config.base_url);
        match match_qr(&url, config.manage_token.is_empty() || !token.is_empty()) {
            Ok(svg) => payload.insert("matchQr".into(), json!(svg)),
            Err(problem) => payload.insert("matchQrProblem".into(), json!(problem)),
        };
        payload.insert("matchUrl".into(), json!(url));
        let played = meetup.has_recorded_results();
        payload.insert("hasRecordedResults".into(), json!(played));
        if teams.len() == 3 {
            fields(&mut payload, 2, "C");
        }
        Value::Object(payload)
    });
    Ok(json!({
        "date": minute(meetup.date.0), "location": meetup.location, "players": roster,
        "teams": teams, "signupOpen": meetup.signup_open(), "capacity": meetup.capacity,
        "substituteSearch": meetup.substitute_search,
    }))
}

/// `url` as an SVG QR code, or why another device could not open it: `local` when its host
/// is this machine or it has none, `no_match_token` when it carries no token that the
/// core would take (`token_ok` false).
fn match_qr(url: &str, token_ok: bool) -> Result<String, &'static str> {
    if is_local(url) {
        return Err("local");
    }
    if !token_ok {
        return Err("no_match_token");
    }
    let code = qrcode::QrCode::new(url).map_err(|_| "local")?;
    let svg = code.render::<qrcode::render::svg::Color>().build();
    // The XML prolog is no use inside an HTML page.
    Ok(svg[svg.find("<svg").unwrap_or(0)..].to_owned())
}

/// Whether only this machine opens `url`: its host is this machine, or it has none.
pub fn is_local(url: &str) -> bool {
    let host = url.split_once("://").map_or("", |(_, rest)| {
        let authority = rest.split(['/', '?']).next().unwrap_or_default();
        match authority.strip_prefix('[') {
            Some(v6) => v6.split(']').next().unwrap_or_default(),
            None => authority.split(':').next().unwrap_or_default(),
        }
    });
    host.is_empty() || host == "localhost" || host == "::1" || host.starts_with("127.")
}

/// A date of the page API body, or the 422 `/manage` shows.
pub fn page_date(text: &str) -> Result<NaiveDateTime, ApiError> {
    IsoDateTime::parse(text)
        .map(|d| d.0)
        .ok_or_else(|| invalid("date_invalid"))
}

/// Required string field `name` of `body`.
pub fn text(body: &Map<String, Value>, name: &str) -> Result<String, ApiError> {
    match body.get(name) {
        None => Err(missing(name)),
        Some(Value::String(value)) => Ok(value.clone()),
        Some(_) => Err(ApiError::invalid(json!(["body", name]), "string_type")),
    }
}

/// Optional string field `name` of `body`, `None` when null.
pub fn optional_text(body: &Map<String, Value>, name: &str) -> Result<Option<String>, ApiError> {
    match body.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => text(body, name).map(Some),
    }
}

/// The optional integer field `capacity` of `body`.
fn optional_capacity(body: &Map<String, Value>) -> Result<Option<i64>, ApiError> {
    match body.get("capacity") {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_i64()
            .map(Some)
            .ok_or_else(|| ApiError::invalid(json!(["body", "capacity"]), "int_type")),
    }
}

/// `date` to the minute, `YYYY-MM-DDTHH:MM`.
pub fn minute(date: NaiveDateTime) -> String {
    date.format("%Y-%m-%dT%H:%M").to_string()
}

/// `text` with its first letter in upper case and the rest in lower case.
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect()
    })
}

/// The 409 for a meetup's refusal.
fn refused(refusal: Refusal) -> ApiError {
    refusal.into()
}

/// The 404 for a date with no meetup.
fn no_meetup() -> ApiError {
    not_found("meetup_not_found")
}

/// A 404 with `code`.
pub fn not_found(code: &'static str) -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, code)
}

/// A 409 with `code`.
pub fn conflict(code: &'static str) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, code)
}

/// A 422 with `code`.
pub fn invalid(code: &'static str) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_url_of_this_machine_or_with_no_host_is_local() {
        for url in [
            "/match",
            "http://localhost/match",
            "http://127.0.0.1:8765/match?token=m",
            "http://[::1]:80/match",
        ] {
            assert_eq!(match_qr(url, true), Err("local"), "{url}");
        }
    }

    #[test]
    fn a_local_url_is_local_before_it_lacks_a_token() {
        assert_eq!(match_qr("http://localhost/match", false), Err("local"));
        assert_eq!(
            match_qr("http://10.0.0.2/match", false),
            Err("no_match_token")
        );
    }

    #[test]
    fn a_reachable_url_is_an_svg_code() {
        let svg = match_qr("http://192.168.1.5:8765/match?token=m", true).unwrap();
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"), "{svg}");
    }
}
