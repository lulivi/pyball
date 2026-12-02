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

//! The meetups `/manage` keeps, over the page API `/api/meetup/*`: the active meetup and
//! the history, creating, moving, relocating, cancelling and closing a meetup, its
//! capacity and substitute search, and reading a pasted callup. Dates are written to the
//! minute, `YYYY-MM-DDTHH:MM`.

use std::collections::HashMap;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use chrono::{Datelike, Duration, Local, NaiveDateTime, NaiveTime, Weekday};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing};
use crate::data::{IsoDateTime, Meetup};
use crate::meetups::callup;
use crate::meetups::{Refusal, active_meetup, close_search_of, record, record_search_opened};
use crate::players::name_order;

/// The `/api/meetup` routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/meetup/active", get(active).delete(cancel))
        .route("/api/meetup/history", get(history))
        .route("/api/meetup/close", post(close))
        .route("/api/meetup/parse-callup", post(parse_callup))
        .route("/api/meetup/create", post(create))
        .route("/api/meetup/create-next", post(create_next))
        .route("/api/meetup/date", post(move_date))
        .route("/api/meetup/location", post(relocate))
        .route("/api/meetup/capacity", post(set_capacity))
        .route("/api/meetup/substitute-search/open", post(open_search))
        .route("/api/meetup/substitute-search/close", post(close_search))
        .with_state(state)
}

/// The active meetup with or without teams, or 404.
async fn active(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    active_reply(&state)
}

/// The closed meetups, newest first.
async fn history(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let closed = state.data.meetups()?.into_iter().rev().filter(|m| m.closed);
    let closed: Vec<Value> = closed
        .map(|m| json!({ "date": minute(m.date.0), "location": m.location }))
        .collect();
    Ok(Json(json!(closed)))
}

/// Delete the active meetup, or 404/409 if none exists or it has a recorded result.
async fn cancel(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let _lock = state.data.lock_meetups();
    let meetup = active_meetup(state.data.meetups()?)
        .ok_or_else(|| not_found("No active meetup to cancel"))?;
    if meetup.has_recorded_results() {
        return Err(conflict("Meetup has a recorded result, cannot cancel"));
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
    let mut meetup = active_meetup(state.data.meetups()?)
        .ok_or_else(|| not_found("No active meetup to close"))?;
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
    let date = date.ok_or_else(|| invalid("Cannot read the callup date"))?;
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
    let ids = ids.ok_or_else(|| {
        ApiError::invalid(
            json!(["body", "player_ids"]),
            "Input should be a valid list of strings",
            "list_type",
        )
    })?;
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let existing = state.data.meetup_at(date)?;
    let ids = ids
        .iter()
        .map(|id| {
            Uuid::parse_str(id).map_err(|_| invalid(&format!("Invalid player ID format: '{id}'")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let config = &state.config;
    let (kind, mut meetup) = match existing {
        None => {
            let meetup = Meetup::new(date, config.location.clone(), config.meetup_capacity);
            ("meetup.created", meetup)
        }
        Some(meetup) if meetup.closed => {
            return Err(conflict("Match already finished, cannot reset"));
        }
        Some(meetup) if meetup.has_recorded_results() => {
            return Err(conflict(
                "Meetup has a recorded result, cannot reset the roster",
            ));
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
    let config = &state.config;
    let date = next_default_date(&config.default_week_day, &config.default_hour);
    let _lock = state.data.lock_meetups();
    if state.data.meetup_at(date)?.is_some() {
        return Err(conflict("A meetup already exists at the next default date"));
    }
    let meetup = Meetup::new(date, config.location.clone(), config.meetup_capacity);
    state.data.save_meetup(&meetup)?;
    record(&state, "meetup.created", &meetup, Map::new())?;
    Ok(Json(present(&state, &meetup)?))
}

/// Move a meetup to a new date, renaming its file.
async fn move_date(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let (old, new) = (text(&body, "old_date")?, text(&body, "new_date")?);
    let (old, new) = (page_date(&old)?, page_date(&new)?);
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(old)?.ok_or_else(no_meetup)?;
    if meetup.closed {
        return Err(conflict("Match already finished, cannot change the date"));
    }
    if state.data.meetup_at(new)?.is_some() {
        return Err(conflict("A meetup already exists at new_date"));
    }
    state.data.delete_meetup(old)?;
    meetup.date = IsoDateTime(new);
    state.data.save_meetup(&meetup)?;
    let mut extra = Map::new();
    extra.insert("previous_date".into(), json!(IsoDateTime(old)));
    record(&state, "meetup.date_changed", &meetup, extra)?;
    Ok(Json(where_and_when(&meetup)))
}

/// Change a meetup's location, trimmed.
async fn relocate(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let (date, location) = (text(&body, "date")?, text(&body, "location")?);
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if meetup.closed {
        return Err(conflict(
            "Match already finished, cannot change the location",
        ));
    }
    let location = location.trim();
    if location.is_empty() {
        return Err(invalid("Location cannot be empty"));
    }
    if meetup.location != location {
        meetup.location = location.to_owned();
        state.data.save_meetup(&meetup)?;
        record(&state, "meetup.location_changed", &meetup, Map::new())?;
    }
    Ok(Json(where_and_when(&meetup)))
}

/// Set how many players a meetup plays with, and answer the active meetup.
async fn set_capacity(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let date = text(&body, "date")?;
    let capacity = match body.get("capacity") {
        None => return Err(missing("capacity")),
        Some(value) => value.as_i64().ok_or_else(|| {
            ApiError::invalid(
                json!(["body", "capacity"]),
                "Input should be a valid integer",
                "int_type",
            )
        })?,
    };
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if capacity < 2 {
        return Err(invalid("La capacidad debe ser al menos 2"));
    }
    let capacity = u32::try_from(capacity).unwrap_or(u32::MAX);
    let previous = meetup.capacity;
    meetup.set_capacity(capacity).map_err(refused)?;
    state.data.save_meetup(&meetup)?;
    if meetup.capacity != previous {
        record(&state, "meetup.capacity_changed", &meetup, Map::new())?;
    }
    active_reply(&state)
}

/// Open a meetup's substitute search, and answer the active meetup; reopening announces
/// nothing.
async fn open_search(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let date = page_date(&text(&json_object(&body)?, "date")?)?;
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
async fn close_search(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let date = page_date(&text(&json_object(&body)?, "date")?)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    close_search_of(&state, &mut meetup)?;
    active_reply(&state)
}

/// The name a roster or team shows for a player no longer in `players.json`.
const UNKNOWN_PLAYER: &str = "(desconocido)";

/// The active meetup, as the page API answers it.
pub fn active_reply(state: &ApiState) -> Result<Json<Value>, ApiError> {
    let meetup =
        active_meetup(state.data.meetups()?).ok_or_else(|| not_found("No active meetup found"))?;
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
                json!(capitalize(&config.team_colors[i])),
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

/// The next `default_week_day` (Wednesday if unknown) at `default_hour`, never today.
fn next_default_date(default_week_day: &str, default_hour: &str) -> NaiveDateTime {
    let target = default_week_day.parse::<Weekday>().unwrap_or(Weekday::Wed);
    let today = Local::now().date_naive();
    let ahead = (target.num_days_from_monday() + 7 - today.weekday().num_days_from_monday()) % 7;
    let ahead = if ahead == 0 { 7 } else { ahead };
    let time = NaiveTime::parse_from_str(default_hour, "%H:%M").unwrap_or(NaiveTime::MIN);
    (today + Duration::days(ahead.into())).and_time(time)
}

/// A date of the page API body, or the 422 `/manage` shows.
pub fn page_date(text: &str) -> Result<NaiveDateTime, ApiError> {
    IsoDateTime::parse(text)
        .map(|d| d.0)
        .ok_or_else(|| invalid("Invalid date format. Use ISO 8601: YYYY-MM-DDTHH:MM"))
}

/// Required string field `name` of `body`.
pub fn text(body: &Map<String, Value>, name: &str) -> Result<String, ApiError> {
    match body.get(name) {
        None => Err(missing(name)),
        Some(Value::String(value)) => Ok(value.clone()),
        Some(_) => Err(ApiError::invalid(
            json!(["body", name]),
            "Input should be a valid string",
            "string_type",
        )),
    }
}

/// The date and location of `meetup`.
fn where_and_when(meetup: &Meetup) -> Value {
    json!({ "date": minute(meetup.date.0), "location": meetup.location })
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

/// A meetup's refusal in the words `/manage` shows.
fn refused(refusal: Refusal) -> ApiError {
    match refusal {
        Refusal::Full { .. } => conflict("Ya estáis completos"),
        _ => conflict("Los equipos ya están hechos"),
    }
}

/// The 404 for a date with no meetup.
fn no_meetup() -> ApiError {
    not_found("No meetup found at the given date")
}

/// A 404 with `detail`.
pub fn not_found(detail: &str) -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, detail)
}

/// A 409 with `detail`.
pub fn conflict(detail: &str) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, detail)
}

/// A 422 with `detail`.
pub fn invalid(detail: &str) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, detail)
}
