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

//! Meetups: the rules their roster, capacity and substitute search follow, the events each
//! change records, and `/api/v1/meetups`, where plugins find and change them. A change
//! holds [`DataDir::lock_meetups`](crate::data::DataDir::lock_meetups) from its read to its
//! event, so changes and their events never interleave.

pub mod callup;
pub mod page;

use std::fmt;

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDateTime, NaiveTime, Weekday};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing};
use crate::config::Config;
use crate::data::{Group, IsoDateTime, Meetup, Player};

/// Why a meetup refuses a change.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// Its teams are made, so signup is over; the text says what was refused.
    SignupClosed(&'static str),
    /// Its roster already reached its capacity.
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Full { players: usize, capacity: u32 },
    /// The player is not on its roster.
    NotIn(Uuid),
}

/// The `/api/v1` meetup routes, for [`crate::api::router`] to serve.
pub fn routes() -> Router<ApiState> {
    Router::new()
        .route("/meetups", get(find).post(create))
        .route("/meetups/active", get(active))
        .route("/meetups/next", post(create_next))
        .route("/meetups/{meetup_id}", delete(cancel))
        .route(
            "/meetups/{meetup_id}/players/{player_id}",
            put(join).delete(leave),
        )
        .route("/meetups/{meetup_id}/capacity", put(set_capacity))
        .route(
            "/meetups/{meetup_id}/substitute-search",
            post(open_search).delete(close_search),
        )
}

impl Meetup {
    /// A new meetup at `date`, with no players.
    pub fn new(date: NaiveDateTime, location: String, capacity: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            date: IsoDateTime(date),
            location,
            players: vec![],
            teams: None,
            matches: vec![],
            closed: false,
            capacity,
            substitute_search: false,
        }
    }

    /// Whether players may still join or leave: until its teams are made.
    pub fn signup_open(&self) -> bool {
        self.teams.is_none()
    }

    /// Whether any of its matches has a result.
    pub fn has_recorded_results(&self) -> bool {
        self.matches.iter().any(|m| m.result.is_some())
    }

    /// Add `player` once; reaching the capacity closes the substitute search.
    pub fn join(&mut self, player: Uuid) -> Result<(), Refusal> {
        if !self.signup_open() {
            return Err(Refusal::SignupClosed(
                "Cannot join a meetup once teams have been assigned.",
            ));
        }
        if !self.players.contains(&player) {
            self.players.push(player);
        }
        self.close_search_if_full();
        Ok(())
    }

    /// Remove `player`. During a search for more than `default_capacity`, a roster back at
    /// that default or below returns the capacity to it.
    pub fn leave(&mut self, player: Uuid, default_capacity: u32) -> Result<(), Refusal> {
        if !self.signup_open() {
            return Err(Refusal::SignupClosed(
                "Cannot leave a meetup once teams have been assigned.",
            ));
        }
        let index = self.players.iter().position(|p| *p == player);
        let index = index.ok_or(Refusal::NotIn(player))?;
        self.players.remove(index);
        self.fall_back_to_default_capacity(default_capacity);
        Ok(())
    }

    /// Replace the whole roster, once each, under the rules of joins and leaves.
    pub fn replace_players(&mut self, players: Vec<Uuid>, default_capacity: u32) {
        self.players.clear();
        for player in players {
            if !self.players.contains(&player) {
                self.players.push(player);
            }
        }
        self.fall_back_to_default_capacity(default_capacity);
        self.close_search_if_full();
    }

    /// Set how many players it plays with, at least 2 as the caller checks; reaching it
    /// closes the substitute search.
    pub fn set_capacity(&mut self, capacity: u32) -> Result<(), Refusal> {
        self.require_signup_open()?;
        self.capacity = capacity;
        self.close_search_if_full();
        Ok(())
    }

    /// Look for substitutes until the roster reaches the capacity.
    pub fn open_search(&mut self) -> Result<(), Refusal> {
        self.require_signup_open()?;
        if self.players.len() >= self.capacity as usize {
            return Err(Refusal::Full {
                players: self.players.len(),
                capacity: self.capacity,
            });
        }
        self.substitute_search = true;
        Ok(())
    }

    /// Drop its teams, and the matches and closing tied to them.
    pub fn clear_teams(&mut self) {
        self.teams = None;
        self.matches.clear();
        self.closed = false;
    }

    /// Close it, dropping a match still being played.
    pub fn close(&mut self) {
        if self.matches.last().is_some_and(|m| m.result.is_none()) {
            self.matches.pop();
        }
        self.closed = true;
    }

    /// Refuse a change to the roster once the teams are made.
    fn require_signup_open(&self) -> Result<(), Refusal> {
        if self.signup_open() {
            return Ok(());
        }
        Err(Refusal::SignupClosed("The meetup already has teams."))
    }

    /// During a substitute search, bring a capacity above `default_capacity` back down to it
    /// once the roster fits it.
    fn fall_back_to_default_capacity(&mut self, default_capacity: u32) {
        let players = self.players.len();
        if self.substitute_search
            && players <= default_capacity as usize
            && default_capacity < self.capacity
        {
            self.capacity = default_capacity;
            self.close_search_if_full();
        }
    }

    /// Close the substitute search once the roster reaches the capacity.
    fn close_search_if_full(&mut self) {
        if self.players.len() >= self.capacity as usize {
            self.substitute_search = false;
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SignupClosed(text) => f.write_str(text),
            Self::Full { players, capacity } => {
                write!(f, "The roster already has {players} of {capacity} players.")
            }
            Self::NotIn(player) => write!(f, "Player '{player}' is not in this meetup"),
        }
    }
}

/// Create an empty meetup at the next `default_week_day` and `default_hour`, never today,
/// with the club's location and capacity; 409 if one exists at that date.
pub fn create_next_meetup(state: &ApiState) -> Result<Meetup, ApiError> {
    let config = &state.config;
    let date = next_default_date(&config.default_week_day, &config.default_hour);
    let _lock = state.data.lock_meetups();
    if state.data.meetup_at(date)?.is_some() {
        let detail = "A meetup already exists at the next default date";
        return Err(ApiError::new(StatusCode::CONFLICT, detail));
    }
    let meetup = Meetup::new(date, config.location.clone(), config.meetup_capacity);
    state.data.save_meetup(&meetup)?;
    record(state, "meetup.created", &meetup, Map::new())?;
    Ok(meetup)
}

/// The active meetup: the latest one not closed yet.
pub fn active_meetup(meetups: Vec<Meetup>) -> Option<Meetup> {
    meetups.into_iter().rev().find(|m| !m.closed)
}

/// Record event `kind` about `meetup` with `extra` fields, then `substitute_search.closed`
/// when its search was open as last recorded and is closed now.
pub fn record(
    state: &ApiState,
    kind: &str,
    meetup: &Meetup,
    extra: Map<String, Value>,
) -> Result<(), ApiError> {
    let was_open = state.events.search_open(&meetup.id.to_string());
    append(state, kind, meetup, extra)?;
    if was_open && !meetup.substitute_search {
        append(state, "substitute_search.closed", meetup, Map::new())?;
    }
    Ok(())
}

/// Record `substitute_search.opened` about `meetup`.
pub fn record_search_opened(state: &ApiState, meetup: &Meetup) -> Result<(), ApiError> {
    append(state, "substitute_search.opened", meetup, Map::new())
}

/// Close `meetup`'s substitute search, save it and record `substitute_search.closed`;
/// closing a search that is not open changes nothing and announces nothing.
pub fn close_search_of(state: &ApiState, meetup: &mut Meetup) -> Result<(), ApiError> {
    if meetup.substitute_search {
        meetup.substitute_search = false;
        state.data.save_meetup(meetup)?;
        append(state, "substitute_search.closed", meetup, Map::new())?;
    }
    Ok(())
}

/// The `/api/v1` shape of `meetup`, a `MeetupOut`: its i-th team wears the club's i-th
/// color.
pub fn meetup_out(meetup: &Meetup, config: &Config) -> Value {
    let emojis = config.team_emojis();
    let teams = meetup.teams.as_ref().map(|teams| {
        teams
            .iter()
            .enumerate()
            .map(|(i, team)| {
                json!({
                    "name": team.name, "color": config.team_colors[i], "emoji": emojis[i],
                    "players": team.players, "goalkeeper": team.goalkeeper,
                })
            })
            .collect::<Vec<_>>()
    });
    let matches: Vec<Value> = meetup
        .matches
        .iter()
        .map(|m| {
            let score = m.result.as_ref().map(|r| [r.score_a, r.score_b]);
            json!({ "teams": m.teams_playing, "score": score })
        })
        .collect();
    json!({
        "id": meetup.id, "date": meetup.date, "location": meetup.location,
        "capacity": meetup.capacity, "substitute_search": meetup.substitute_search,
        "players": meetup.players, "teams": teams, "matches": matches, "closed": meetup.closed,
    })
}

/// Return the meetup at `date`, as a list of zero or one.
async fn find(
    State(state): State<ApiState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let query: Vec<(String, String)> =
        serde_urlencoded::from_str(query.as_deref().unwrap_or("")).unwrap_or_default();
    let date = query.iter().rev().find(|(k, _)| k == "date");
    let Some((_, date)) = date else {
        return Err(ApiError::invalid_query(
            "query",
            "date",
            "Field required",
            "missing",
        ));
    };
    let date = plugin_date(date).ok_or_else(|| {
        ApiError::invalid_query("query", "date", INVALID_DATETIME, "datetime_parsing")
    })?;
    let found = state.data.meetup_at(date)?;
    let found: Vec<Value> = found.iter().map(|m| out(&state, m)).collect();
    Ok(Json(json!(found)))
}

/// Create the meetup at the club's next default date; 409 if one exists there.
async fn create_next(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let meetup = create_next_meetup(&state)?;
    Ok((StatusCode::CREATED, Json(out(&state, &meetup))).into_response())
}

/// Create an empty meetup; 409 if one exists at that date.
async fn create(
    State(state): State<ApiState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let body = json_object(&body)?;
    let date = match body.get("date") {
        None => return Err(missing("date")),
        Some(Value::String(text)) => plugin_date(text),
        Some(_) => None,
    };
    let date = date.ok_or_else(|| {
        ApiError::invalid(
            json!(["body", "date"]),
            INVALID_DATETIME,
            "datetime_parsing",
        )
    })?;
    let location = match body.get("location") {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) if text.is_empty() => None,
        Some(Value::String(text)) => Some(text.trim().to_owned()),
        Some(_) => {
            return Err(ApiError::invalid(
                json!(["body", "location"]),
                "Input should be a valid string",
                "string_type",
            ));
        }
    };
    if location.as_deref() == Some("") {
        let detail = "Location cannot be empty";
        return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, detail));
    }
    let capacity = match body.get("capacity") {
        None | Some(Value::Null) => state.config.meetup_capacity,
        Some(value) => capacity(value)?,
    };
    let _lock = state.data.lock_meetups();
    if state.data.meetup_at(date)?.is_some() {
        let detail = "A meetup already exists at that date";
        return Err(ApiError::new(StatusCode::CONFLICT, detail));
    }
    let location = location.unwrap_or_else(|| state.config.location.clone());
    let meetup = Meetup::new(date, location, capacity);
    state.data.save_meetup(&meetup)?;
    record(&state, "meetup.created", &meetup, Map::new())?;
    Ok((StatusCode::CREATED, Json(out(&state, &meetup))).into_response())
}

/// Return the active meetup: the latest one not closed yet.
async fn active(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let meetup = active_meetup(state.data.meetups()?).ok_or_else(no_active)?;
    Ok(Json(out(&state, &meetup)))
}

/// Cancel the active meetup; 409 for any other meetup or one with results.
async fn cancel(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let _lock = state.data.lock_meetups();
    let meetup = by_id(&state, &meetup_id)?;
    let active = active_meetup(state.data.meetups()?).ok_or_else(no_active)?;
    if meetup.id != active.id {
        let detail = "Only the active meetup can be cancelled";
        return Err(ApiError::new(StatusCode::CONFLICT, detail));
    }
    if meetup.has_recorded_results() {
        let date = meetup.date.0.format("%Y-%m-%d %H:%M:%S");
        let detail = format!("Meetup at {date} already has a recorded result, cannot cancel.");
        return Err(ApiError::new(StatusCode::CONFLICT, &detail));
    }
    state.data.delete_meetup(meetup.date.0)?;
    record(&state, "meetup.cancelled", &meetup, Map::new())?;
    Ok(Json(out(&state, &meetup)))
}

/// Add a player to the roster; nothing happens if they are already in.
async fn join(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path((meetup_id, player_id)): Path<(String, String)>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = by_id(&state, &meetup_id)?;
    let player = known_player(&state, &player_id)?;
    if meetup.players.contains(&player.id) {
        return Ok(Json(out(&state, &meetup)));
    }
    meetup.join(player.id).map_err(conflict)?;
    state.data.save_meetup(&meetup)?;
    record(&state, "player.joined", &meetup, roster_change(&player))?;
    Ok(Json(out(&state, &meetup)))
}

/// Remove a player from the roster.
async fn leave(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path((meetup_id, player_id)): Path<(String, String)>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = by_id(&state, &meetup_id)?;
    let player = known_player(&state, &player_id)?;
    meetup
        .leave(player.id, state.config.meetup_capacity)
        .map_err(conflict)?;
    state.data.save_meetup(&meetup)?;
    record(&state, "player.left", &meetup, roster_change(&player))?;
    Ok(Json(out(&state, &meetup)))
}

/// Set how many players the meetup plays with.
async fn set_capacity(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let body = json_object(&body)?;
    let capacity = capacity(body.get("capacity").ok_or_else(|| missing("capacity"))?)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = by_id(&state, &meetup_id)?;
    let previous = meetup.capacity;
    meetup.set_capacity(capacity).map_err(conflict)?;
    state.data.save_meetup(&meetup)?;
    if meetup.capacity != previous {
        record(&state, "meetup.capacity_changed", &meetup, Map::new())?;
    }
    Ok(Json(out(&state, &meetup)))
}

/// Open the substitute search; 409 if the roster is full or teams exist. Opening a search
/// that is already open changes nothing and announces nothing.
async fn open_search(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = by_id(&state, &meetup_id)?;
    if !meetup.substitute_search {
        meetup.open_search().map_err(conflict)?;
        state.data.save_meetup(&meetup)?;
        record_search_opened(&state, &meetup)?;
    }
    Ok(Json(out(&state, &meetup)))
}

/// Close the substitute search; closing one that is not open announces nothing.
async fn close_search(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:write"))?;
    let _lock = state.data.lock_meetups();
    let mut meetup = by_id(&state, &meetup_id)?;
    close_search_of(&state, &mut meetup)?;
    Ok(Json(out(&state, &meetup)))
}

/// The message of a date that does not parse.
const INVALID_DATETIME: &str = "Input should be a valid datetime";

/// Append a `kind` event about `meetup`, with `extra` fields, to the event log.
fn append(
    state: &ApiState,
    kind: &str,
    meetup: &Meetup,
    extra: Map<String, Value>,
) -> Result<(), ApiError> {
    let meetup = meetup_out(meetup, &state.config);
    state.events.append(kind, meetup, extra).map_err(|e| {
        tracing::error!("data/events.jsonl: {e}");
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
    })?;
    Ok(())
}

/// `meetup` as the plugin API answers it.
fn out(state: &ApiState, meetup: &Meetup) -> Value {
    meetup_out(meetup, &state.config)
}

/// A date of the plugin API: ISO 8601, its offset if any dropped.
fn plugin_date(text: &str) -> Option<NaiveDateTime> {
    if let Ok(date) = DateTime::parse_from_rfc3339(text.trim()) {
        return Some(date.naive_local());
    }
    IsoDateTime::parse(text).map(|d| d.0)
}

/// A capacity field: an integer of at least 2.
fn capacity(value: &Value) -> Result<u32, ApiError> {
    let invalid =
        |message: &str, kind: &str| ApiError::invalid(json!(["body", "capacity"]), message, kind);
    let Some(capacity) = value.as_i64() else {
        return Err(invalid("Input should be a valid integer", "int_type"));
    };
    if capacity < 2 {
        return Err(invalid(
            "Input should be greater than or equal to 2",
            "greater_than_equal",
        ));
    }
    Ok(u32::try_from(capacity).unwrap_or(u32::MAX))
}

/// The meetup with id `meetup_id`, or a 404 for an unknown or malformed one.
pub fn by_id(state: &ApiState, meetup_id: &str) -> Result<Meetup, ApiError> {
    let id = Uuid::parse_str(meetup_id).ok();
    let meetups = state.data.meetups()?;
    let meetup = meetups.into_iter().find(|m| Some(m.id) == id);
    meetup.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "No such meetup"))
}

/// The player with id `player_id`, or a 422 for an unknown or malformed one.
pub fn known_player(state: &ApiState, player_id: &str) -> Result<Player, ApiError> {
    let id = Uuid::parse_str(player_id).ok();
    let player = state.data.players()?.into_iter().find(|p| Some(p.id) == id);
    player.ok_or_else(|| {
        let detail = format!("Unknown player {player_id}");
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, &detail)
    })
}

/// The fields a `player.joined` or `player.left` event adds.
fn roster_change(player: &Player) -> Map<String, Value> {
    let mut extra = Map::new();
    extra.insert("player".into(), json!(player));
    let substitute = player.group == Group::Substitute;
    extra.insert("is_substitute".into(), substitute.into());
    extra
}

/// The 409 for `refusal`.
fn conflict(refusal: Refusal) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, &refusal.to_string())
}

/// The 404 when no meetup is active.
fn no_active() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "No active meetup")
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

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn meetup(players: u128, capacity: u32) -> Meetup {
        let date = NaiveDate::from_ymd_opt(2026, 12, 2)
            .unwrap()
            .and_hms_opt(20, 0, 0);
        let mut meetup = Meetup::new(date.unwrap(), "Campo".into(), capacity);
        meetup.players = (1..=players).map(Uuid::from_u128).collect();
        meetup
    }

    #[test]
    fn a_search_past_the_default_falls_back_to_it_when_the_roster_does() {
        let mut meetup = meetup(11, 14);
        meetup.open_search().unwrap();
        meetup.leave(Uuid::from_u128(11), 10).unwrap();
        assert_eq!((meetup.capacity, meetup.substitute_search), (10, false));
    }

    #[test]
    fn a_search_falling_back_below_the_default_stays_open() {
        let mut meetup = meetup(9, 12);
        meetup.open_search().unwrap();
        meetup.leave(Uuid::from_u128(9), 10).unwrap();
        assert_eq!((meetup.capacity, meetup.substitute_search), (10, true));
    }
}
