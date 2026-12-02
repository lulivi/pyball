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
//! The teams `/manage` makes, over the page API: generating them with an algorithm,
//! assigning them by hand and destroying them, each answered with the active meetup.

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::routing::post;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing};
use crate::data::{Meetup, Team};
use crate::meetups::page::{active_reply, conflict, invalid, not_found, page_date, text};
use crate::meetups::record;
use crate::teams::{Algorithm, TEAM_NAMES, build_teams};

/// The team routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/meetup/generate-teams", post(generate))
        .route("/api/meetup/assign-teams", post(assign))
        .route("/api/meetup/destroy-teams", post(destroy))
        .with_state(state)
}

/// Make the teams of the meetup at `date` with `algorithm`, `balanceado` by default.
async fn generate(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let date = text(&body, "date")?;
    let algorithm = optional_text(&body, "algorithm")?;
    let count = team_count(&body)?;
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if meetup.closed {
        return Err(conflict("Match already finished, cannot regenerate teams"));
    }
    let algorithm =
        Algorithm::parse(algorithm.as_deref().unwrap_or("balanceado")).map_err(|e| invalid(&e))?;
    if !(2..=3).contains(&count) {
        return Err(invalid("team_count must be 2 or 3"));
    }
    if meetup.has_recorded_results() {
        return Err(conflict(
            "Meetup has a recorded result, cannot regenerate teams",
        ));
    }
    build_teams(&state, &mut meetup, algorithm, count as usize)?;
    updated(&state, &meetup, "teams.set")
}

/// Set the teams of the meetup at `date` by hand; its roster becomes their players.
async fn assign(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let date = text(&body, "date")?;
    let mut groups = vec![ids(&body, "team_a_ids")?, ids(&body, "team_b_ids")?];
    if let Some(c) = optional_ids(&body, "team_c_ids")? {
        groups.push(c);
    }
    let keepers = [
        optional_text(&body, "team_a_goalkeeper_id")?,
        optional_text(&body, "team_b_goalkeeper_id")?,
        optional_text(&body, "team_c_goalkeeper_id")?,
    ];
    let date = page_date(&date)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if meetup.closed {
        return Err(conflict("Match already finished, cannot reassign teams"));
    }
    let groups: Vec<Vec<Uuid>> = groups
        .iter()
        .map(|group| group.iter().map(|id| player_id(id)).collect())
        .collect::<Result<_, _>>()?;
    let all: Vec<Uuid> = groups.concat();
    refuse_duplicates(&all, groups.len() == 3)?;
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let (smallest, largest) = (sizes.iter().min().unwrap(), sizes.iter().max().unwrap());
    if largest - smallest > 1 {
        let sizes: Vec<String> = sizes.iter().map(ToString::to_string).collect();
        return Err(invalid(&format!(
            "Los equipos deben tener un tamaño similar, máximo 1 de diferencia ({})",
            sizes.join(" vs ")
        )));
    }
    let mut teams = vec![];
    for ((group, keeper), name) in groups.into_iter().zip(keepers).zip(TEAM_NAMES) {
        let keeper = keeper
            .filter(|k| !k.is_empty())
            .map(|k| player_id(&k))
            .transpose()?;
        if keeper.is_some_and(|k| !group.contains(&k)) {
            return Err(invalid(
                "El portero debe ser uno de los jugadores de su equipo",
            ));
        }
        teams.push(Team {
            name: name.to_owned(),
            players: group,
            goalkeeper: keeper,
        });
    }
    meetup.players = all;
    meetup
        .set_teams(teams)
        .map_err(|_| conflict("Meetup has a recorded result, cannot change the number of teams"))?;
    meetup.open_first_round(&mut rand::rng());
    updated(&state, &meetup, "teams.set")
}

/// Drop the teams of the meetup at `date`, reopening signup.
async fn destroy(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let date = page_date(&text(&body, "date")?)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = state.data.meetup_at(date)?.ok_or_else(no_meetup)?;
    if meetup.teams.is_none() {
        return Err(conflict("Cannot destroy teams: meetup has no teams"));
    }
    if meetup.has_recorded_results() {
        return Err(conflict(
            "Cannot destroy teams: a match result is already recorded",
        ));
    }
    meetup.clear_teams();
    updated(&state, &meetup, "teams.dropped")
}

/// Save `meetup`, record `kind` about it, and answer the active meetup.
fn updated(state: &ApiState, meetup: &Meetup, kind: &str) -> Result<Json<Value>, ApiError> {
    state.data.save_meetup(meetup)?;
    record(state, kind, meetup, Map::new())?;
    active_reply(state)
}

/// Refuse players in more than one team, naming them.
fn refuse_duplicates(all: &[Uuid], three_teams: bool) -> Result<(), ApiError> {
    let mut repeated: Vec<Uuid> = vec![];
    for (i, id) in all.iter().enumerate() {
        if all[..i].contains(id) && !repeated.contains(id) {
            repeated.push(*id);
        }
    }
    if repeated.is_empty() {
        return Ok(());
    }
    let label = if three_teams {
        "más de un equipo"
    } else {
        "los dos equipos"
    };
    let ids: Vec<String> = repeated.iter().map(ToString::to_string).collect();
    Err(invalid(&format!(
        "Jugadores asignados a {label}: {}",
        ids.join(", ")
    )))
}

/// A player id as `/manage` sends it, or the 422 it shows.
fn player_id(text: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(text).map_err(|_| invalid(&format!("Invalid player ID format: '{text}'")))
}

/// Optional string field `name` of `body`, `None` when null.
fn optional_text(body: &Map<String, Value>, name: &str) -> Result<Option<String>, ApiError> {
    match body.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => text(body, name).map(Some),
    }
}

/// Required list of strings `name` of `body`.
fn ids(body: &Map<String, Value>, name: &str) -> Result<Vec<String>, ApiError> {
    optional_ids(body, name)?.ok_or_else(|| missing(name))
}

/// Optional list of strings `name` of `body`, `None` when missing or null.
fn optional_ids(body: &Map<String, Value>, name: &str) -> Result<Option<Vec<String>>, ApiError> {
    let items = match body.get(name) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Array(items)) => items,
        Some(_) => {
            let message = "Input should be a valid list";
            return Err(ApiError::invalid(
                json!(["body", name]),
                message,
                "list_type",
            ));
        }
    };
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            item.as_str().map(str::to_owned).ok_or_else(|| {
                let message = "Input should be a valid string";
                ApiError::invalid(json!(["body", name, i]), message, "string_type")
            })
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// The `team_count` field of `body`, 2 when missing.
fn team_count(body: &Map<String, Value>) -> Result<i64, ApiError> {
    match body.get("team_count") {
        None => Ok(2),
        Some(value) => value.as_i64().ok_or_else(|| {
            let message = "Input should be a valid integer";
            ApiError::invalid(json!(["body", "team_count"]), message, "int_type")
        }),
    }
}

/// The 404 for a date with no meetup.
fn no_meetup() -> ApiError {
    not_found("No meetup found at the given date")
}
