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
//! `/api/players/{id}/edit` renames, regroups and repositions one, and `DELETE
//! /api/players/{id}` deletes one. A name is trimmed and unique ignoring case.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState};
use crate::data::{Group, Player, Position};

/// The `/api/players` routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/players", get(list).post(create))
        .route("/api/players/{player_id}", delete(remove))
        .route("/api/players/{player_id}/edit", post(edit))
        .with_state(state)
}

/// Every player, in `players.json` order.
async fn list(State(state): State<ApiState>) -> Result<Json<Vec<Player>>, ApiError> {
    Ok(Json(state.data.players()?))
}

/// Create a player, a substitute unless the body says otherwise; 409 if the name is taken.
async fn create(State(state): State<ApiState>, body: Bytes) -> Result<Response, ApiError> {
    let body = object(&body)?;
    let name = text(&body, "name")?.ok_or_else(|| missing("name"))?;
    let group = text(&body, "group")?.unwrap_or_else(|| "substitute".to_owned());
    let (name, group, position) = validate(&name, &group, &body)?;
    let player = state.data.update_players(|players| {
        let lowered = name.to_lowercase();
        if players.iter().any(|p| p.name.to_lowercase() == lowered) {
            let detail = format!("A player named {} already exists", py_repr(&name));
            return Err(ApiError::new(StatusCode::CONFLICT, &detail));
        }
        let player = Player {
            id: Uuid::new_v4(),
            name,
            group,
            position,
        };
        players.push(player.clone());
        Ok(player)
    })?;
    Ok((StatusCode::CREATED, Json(player)).into_response())
}

/// Rename a player and set their group and position.
async fn edit(
    State(state): State<ApiState>,
    Path(player_id): Path<String>,
    body: Bytes,
) -> Result<Json<Player>, ApiError> {
    let body = object(&body)?;
    let name = text(&body, "name")?.ok_or_else(|| missing("name"))?;
    let group = text(&body, "group")?.ok_or_else(|| missing("group"))?;
    let (name, group, position) = validate(&name, &group, &body)?;
    let id = parse_id(&player_id)?;
    let player = state.data.update_players(|players| {
        let index = find(players, id, &player_id)?;
        let lowered = name.to_lowercase();
        if players
            .iter()
            .any(|p| p.id != id && p.name.to_lowercase() == lowered)
        {
            let detail = format!("Name '{name}' is already taken by another player");
            return Err(ApiError::new(StatusCode::CONFLICT, &detail));
        }
        players[index] = Player {
            id,
            name,
            group,
            position,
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

/// The trimmed name, group and position of a create or edit body, or the 422 `/manage`
/// shows.
fn validate(
    name: &str,
    group: &str,
    body: &Map<String, Value>,
) -> Result<(String, Group, Option<Position>), ApiError> {
    let invalid = |detail: &str| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, detail);
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("Name cannot be empty"));
    }
    let group = parse(group).ok_or_else(|| invalid("Group must be 'regular' or 'substitute'"))?;
    let position = match text(body, "position")? {
        None => None,
        Some(position) => Some(
            parse(&position)
                .ok_or_else(|| invalid(&format!("Invalid position: {}", py_repr(&position))))?,
        ),
    };
    Ok((name.to_owned(), group, position))
}

/// A lowercase enum value, such as a [`Group`] or a [`Position`], from its name.
fn parse<T: DeserializeOwned>(value: &str) -> Option<T> {
    serde_json::from_value(Value::String(value.to_owned())).ok()
}

/// The JSON object a body holds, or the 422 for one that holds none.
fn object(body: &[u8]) -> Result<Map<String, Value>, ApiError> {
    if body.is_empty() {
        return Err(ApiError::invalid(
            json!(["body"]),
            "Field required",
            "missing",
        ));
    }
    match serde_json::from_slice(body) {
        Ok(Value::Object(fields)) => Ok(fields),
        Ok(_) => Err(ApiError::invalid(
            json!(["body"]),
            "Input should be a valid dictionary or object to extract fields from",
            "model_attributes_type",
        )),
        Err(_) => Err(ApiError::invalid(
            json!(["body"]),
            "JSON decode error",
            "json_invalid",
        )),
    }
}

/// Field `name` of `body` if present: a string, or null for none; anything else is a 422.
fn text(body: &Map<String, Value>, name: &str) -> Result<Option<String>, ApiError> {
    match body.get(name) {
        None | Some(Value::Null) if name == "position" => Ok(None),
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(ApiError::invalid(
            json!(["body", name]),
            "Input should be a valid string",
            "string_type",
        )),
    }
}

fn missing(name: &str) -> ApiError {
    ApiError::invalid(json!(["body", name]), "Field required", "missing")
}

fn parse_id(player_id: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(player_id).map_err(|_| {
        let detail = format!("Invalid player ID format: '{player_id}'");
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, &detail)
    })
}

/// The index of player `id`, or a 404 naming it as the request did.
fn find(players: &[Player], id: Uuid, player_id: &str) -> Result<usize, ApiError> {
    players.iter().position(|p| p.id == id).ok_or_else(|| {
        let detail = format!("Player with id '{player_id}' not found");
        ApiError::new(StatusCode::NOT_FOUND, &detail)
    })
}

/// Python's `repr()` of a string, as the error texts quote names: single quotes, or double
/// ones when it holds a `'` and no `"`.
fn py_repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_quoted_as_python_quotes_them() {
        for (name, quoted) in [
            ("Ana", "'Ana'"),
            ("O'Neil", "\"O'Neil\""),
            ("O'Neil \"Jr\"", "'O\\'Neil \"Jr\"'"),
            ("a\\b", "'a\\\\b'"),
            ("Álvaro", "'Álvaro'"),
        ] {
            assert_eq!(py_repr(name), quoted);
        }
    }
}
