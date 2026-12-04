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

//! The players `/manage` keeps, over the page API: `/api/players` lists and creates them,
//! `PATCH /api/players/{id}` renames, regroups and repositions and rates one, and `DELETE
//! /api/players/{id}` deletes one. A name is trimmed and unique ignoring case.

pub mod fuzzy;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing};
use crate::data::{Group, Player, Position};
use crate::players::fuzzy::fold;

/// The `/api/players` routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/players", get(list).post(create))
        .route("/api/players/{player_id}", patch(edit).delete(remove))
        .with_state(state)
}

/// The sort key of a player name: ignoring case and accents, then the name as is.
pub fn name_order(name: &str) -> (String, String) {
    (fold(name), name.to_owned())
}

/// Every player, in `players.json` order.
async fn list(State(state): State<ApiState>) -> Result<Json<Vec<Player>>, ApiError> {
    Ok(Json(state.data.players()?))
}

/// Create a player, a substitute unless the body says otherwise; 409 if the name is taken.
async fn create(State(state): State<ApiState>, body: Bytes) -> Result<Response, ApiError> {
    let body = json_object(&body)?;
    let name = text(&body, "name")?.ok_or_else(|| missing("name"))?;
    let group = text(&body, "group")?.unwrap_or_else(|| "substitute".to_owned());
    let (name, group, position, skill) = validate(&name, &group, &body)?;
    let player = state.data.update_players(|players| {
        let lowered = name.to_lowercase();
        if players.iter().any(|p| p.name.to_lowercase() == lowered) {
            return Err(taken(&name));
        }
        let player = Player {
            id: Uuid::new_v4(),
            name,
            group,
            position,
            skill,
        };
        players.push(player.clone());
        Ok(player)
    })?;
    Ok((StatusCode::CREATED, Json(player)).into_response())
}

/// Rename a player and set their group, position and skill.
async fn edit(
    State(state): State<ApiState>,
    Path(player_id): Path<String>,
    body: Bytes,
) -> Result<Json<Player>, ApiError> {
    let body = json_object(&body)?;
    let name = text(&body, "name")?.ok_or_else(|| missing("name"))?;
    let group = text(&body, "group")?.ok_or_else(|| missing("group"))?;
    let (name, group, position, skill) = validate(&name, &group, &body)?;
    let id = parse_id(&player_id)?;
    let player = state.data.update_players(|players| {
        let index = find(players, id, &player_id)?;
        let lowered = name.to_lowercase();
        if players
            .iter()
            .any(|p| p.id != id && p.name.to_lowercase() == lowered)
        {
            return Err(taken(&name));
        }
        players[index] = Player {
            id,
            name,
            group,
            position,
            skill,
        };
        Ok(players[index].clone())
    })?;
    Ok(Json(player))
}

/// Delete a player; the meetups they played in keep their id.
async fn remove(
    State(state): State<ApiState>,
    Path(player_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let id = parse_id(&player_id)?;
    state.data.update_players(|players| {
        let index = find(players, id, &player_id)?;
        players.remove(index);
        Ok::<_, ApiError>(())
    })?;
    Ok(Json(json!({ "status": "deleted", "id": player_id })))
}

/// The 409 for a player named `name` when another already is.
fn taken(name: &str) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, "player_name_taken").with(json!({ "name": name }))
}

/// The trimmed name, group, position and skill of a create or edit body, or the 422 `/manage`
/// shows.
fn validate(
    name: &str,
    group: &str,
    body: &Map<String, Value>,
) -> Result<(String, Group, Option<Position>, Option<u8>), ApiError> {
    let invalid = |code| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code);
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("player_name_empty"));
    }
    let group = parse(group).ok_or_else(|| invalid("player_group_invalid"))?;
    let position = match text(body, "position")? {
        None => None,
        Some(position) => Some(parse(&position).ok_or_else(|| {
            invalid("player_position_invalid").with(json!({ "position": position }))
        })?),
    };
    let skill = match body.get("skill") {
        None | Some(Value::Null) => None,
        Some(value) => match value.as_u64() {
            Some(level @ 1..=5) => Some(level as u8),
            _ if value.is_number() => {
                return Err(invalid("player_skill_invalid").with(json!({ "skill": value })));
            }
            _ => return Err(ApiError::invalid(json!(["body", "skill"]), "int_type")),
        },
    };
    Ok((name.to_owned(), group, position, skill))
}

/// A lowercase enum value, such as a [`Group`] or a [`Position`], from its name.
fn parse<T: DeserializeOwned>(value: &str) -> Option<T> {
    serde_json::from_value(Value::String(value.to_owned())).ok()
}

/// Field `name` of `body` if present: a string, or null for none; anything else is a 422.
fn text(body: &Map<String, Value>, name: &str) -> Result<Option<String>, ApiError> {
    match body.get(name) {
        None | Some(Value::Null) if name == "position" => Ok(None),
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(ApiError::invalid(json!(["body", name]), "string_type")),
    }
}

/// `player_id` as a UUID, or a 422 for a malformed one.
fn parse_id(player_id: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(player_id).map_err(|_| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "player_id_invalid")
            .with(json!({ "id": player_id }))
    })
}

/// The index of player `id`, or a 404 naming it as the request did.
fn find(players: &[Player], id: Uuid, player_id: &str) -> Result<usize, ApiError> {
    players.iter().position(|p| p.id == id).ok_or_else(|| {
        ApiError::new(StatusCode::NOT_FOUND, "player_not_found").with(json!({ "id": player_id }))
    })
}
