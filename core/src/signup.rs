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

//! The signup page, where players join or leave the active meetup from one link the club
//! shares: `/signup`, `/api/signup/*` and who may call it. A browser gets in with the link's
//! token, or with the claim it made on a player's name, which outlives the link. While the
//! page is off everything there answers 404. `/api/signup-page/*` is the manager's side, for `/manage`.

use std::collections::HashMap;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use chrono::{Local, Timelike};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::api::{ApiError, ApiState, json_object, missing, random_token, same};
use crate::config::Config;
use crate::data::{Claim, Group, IsoDateTime, Meetup, Player};
use crate::meetups::page::{UNKNOWN_PLAYER, is_local, minute, text};
use crate::meetups::{active_meetup, add_player, by_id, known_player, remove_player};
use crate::pages::{cookie, set_cookie};
use crate::players::name_order;
use crate::settings::{signup_pins, store_signup};
use crate::web::{embedded, page_settings};

/// The cookie holding the token of the signup link.
const LINK_COOKIE: &str = "pyball_signup_token";
/// The cookie holding the token of the browser's claim.
const CLAIM_COOKIE: &str = "pyball_signup_claim";
/// The page of a browser not let in, which tells it why, in the colours of the others.
const NOTICE: &str = r#"<!DOCTYPE html>
<meta name="viewport" content="width=device-width">
<title>PyBall</title>
<link rel="stylesheet" href="/css/tokens.css">
<body style="max-width: 480px; margin: 0 auto; padding: 32px 16px; background: var(--bg); color: var(--text); font: 1.15rem/1.5 system-ui, sans-serif">
<p>{message}</p>
"#;

/// The routes of the signup page, its API and its manager's side.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/signup", get(open))
        .route("/api/signup", get(show))
        .route("/api/signup/settings", get(settings))
        .route("/api/signup/claim", put(claim).delete(release))
        .route("/api/signup/meetups/{meetup_id}", put(join).delete(leave))
        .route("/api/signup-page", get(manage).put(turn))
        .route("/api/signup-page/link", post(new_link))
        .route("/api/signup-page/claims/{player_id}", delete(reset))
        .with_state(state)
}

/// What `/manage` shows of the signup page: whether it is on, its link and the claims.
async fn manage(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(manage_view(&state, &state.config)?))
}

/// Turn the page on or off, keeping its link and claims.
async fn turn(State(state): State<ApiState>, body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = json_object(&body)?;
    let enabled = body.get("enabled").ok_or_else(|| missing("enabled"))?;
    let enabled = enabled
        .as_bool()
        .ok_or_else(|| ApiError::invalid(json!(["body", "enabled"]), "bool_type"))?;
    let config = store_signup(&state, Some(enabled), false).await?;
    Ok(Json(manage_view(&state, &config)?))
}

/// Replace the link, so the old one stops working; the claims stay.
async fn new_link(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let config = store_signup(&state, None, true).await?;
    Ok(Json(manage_view(&state, &config)?))
}

/// Free a player's name, for the real player to claim it.
async fn reset(
    State(state): State<ApiState>,
    Path(player_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    free(&state, known_player(&state, &player_id)?.id)?;
    Ok(Json(manage_view(&state, &state.config)?))
}

/// The signup page of `config` as `/manage` shows it, the claims in name order.
fn manage_view(state: &ApiState, config: &Config) -> Result<Value, ApiError> {
    let url = format!("{}/signup?token={}", config.base_url, config.signup_token);
    let claims = state.data.claims()?;
    let mut players = state.data.players()?;
    players.sort_by_key(|p| name_order(&p.name));
    let claims: Vec<Value> = players
        .iter()
        .filter_map(|p| claims.iter().find(|c| c.player_id == p.id).map(|c| (p, c)))
        .map(|(p, c)| {
            json!({ "player_id": p.id, "name": p.name, "claimed_at": minute(c.claimed_at.0) })
        })
        .collect();
    Ok(json!({
        "enabled": config.signup_enabled, "url": config.signup_enabled.then_some(&url),
        "local": is_local(&url), "manage_token": !config.manage_token.is_empty(),
        "pinned": signup_pins(), "claims": claims,
    }))
}

/// The page itself. The shared link's `?token=` leaves its cookie and redirects to the clean
/// URL; a browser already let in gets the page whatever link it opened, the cookie of its
/// claim renewed. Anyone else is told to ask for the current link.
async fn open(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let config = &state.config;
    let secure = config.base_url.starts_with("https://");
    let token = query.get("token").filter(|_| config.signup_enabled);
    if let Some(token) = token.filter(|t| same(t, &config.signup_token)) {
        let cookie = set_cookie(LINK_COOKIE, token, secure);
        let to = [
            (header::LOCATION, HeaderValue::from_static("/signup")),
            (header::SET_COOKIE, cookie),
        ];
        return Ok((StatusCode::FOUND, to).into_response());
    }
    match admit(&state, &headers) {
        Ok(player) => {
            let mut page = embedded("signup.html");
            let claim = player.and_then(|_| cookie(&headers, CLAIM_COOKIE));
            if let Some(claim) = claim {
                let cookie = set_cookie(CLAIM_COOKIE, claim, secure);
                page.headers_mut().insert(header::SET_COOKIE, cookie);
            }
            Ok(page)
        }
        Err(refused) => {
            let (status, message) = match refused.code {
                "not_found" => (StatusCode::NOT_FOUND, "signup.off"),
                "unauthorized" => (StatusCode::UNAUTHORIZED, "signup.dead_link"),
                _ => return Err(refused),
            };
            let page = NOTICE.replace("{message}", &config.messages.t(message, &[]));
            Ok((status, Html(page)).into_response())
        }
    }
}

/// The player the browser behind `headers` claimed, if any; a claim on a player who left the
/// club is none.
fn claimant(state: &ApiState, headers: &HeaderMap) -> Result<Option<Player>, ApiError> {
    let Some(token) = cookie(headers, CLAIM_COOKIE) else {
        return Ok(None);
    };
    let claims = state.data.claims()?;
    let Some(claim) = claims.iter().find(|c| same(&c.token, token)) else {
        return Ok(None);
    };
    let mut players = state.data.players()?.into_iter();
    Ok(players.find(|p| p.id == claim.player_id))
}

/// Let in a browser with a claim, answering its player, or with the current link's token;
/// 404 while the page is off, 401 for anyone else.
fn admit(state: &ApiState, headers: &HeaderMap) -> Result<Option<Player>, ApiError> {
    if !state.config.signup_enabled {
        return Err(ApiError::new(StatusCode::NOT_FOUND, "not_found"));
    }
    let player = claimant(state, headers)?;
    let link = cookie(headers, LINK_COOKIE);
    if player.is_none() && !link.is_some_and(|t| same(t, &state.config.signup_token)) {
        return Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized"));
    }
    Ok(player)
}

/// The player the browser claimed, or a 409 when it has claimed none.
fn admit_player(state: &ApiState, headers: &HeaderMap) -> Result<Player, ApiError> {
    admit(state, headers)?
        .ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "signup_name_not_claimed"))
}

/// The club's settings the page is drawn with, as `/api/settings` answers them.
async fn settings(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    admit(&state, &headers)?;
    Ok(Json(page_settings(&state.config)))
}

/// What the browser sees: the names to claim, or its player and the active meetup.
async fn show(State(state): State<ApiState>, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let player = admit(&state, &headers)?;
    Ok(Json(view(&state, player.as_ref())?))
}

/// Claim a player's name for this browser, whose cookie it answers with; 409 when another
/// claim holds the name, or this browser holds another name.
async fn claim(
    State(state): State<ApiState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    if admit(&state, &headers)?.is_some() {
        return Err(ApiError::new(StatusCode::CONFLICT, "signup_has_name"));
    }
    let player = known_player(&state, &text(&json_object(&body)?, "player_id")?)?;
    let token = random_token();
    state.data.update_claims(|claims| {
        if claims.iter().any(|c| c.player_id == player.id) {
            return Err(ApiError::new(StatusCode::CONFLICT, "signup_name_claimed")
                .with(json!({ "name": player.name })));
        }
        let now = Local::now().naive_local();
        claims.push(Claim {
            player_id: player.id,
            claimed_at: IsoDateTime(now.with_nanosecond(0).unwrap_or(now)),
            token: token.clone(),
        });
        Ok(())
    })?;
    let secure = state.config.base_url.starts_with("https://");
    let cookie = set_cookie(CLAIM_COOKIE, &token, secure);
    let body = Json(view(&state, Some(&player))?);
    Ok(([(header::SET_COOKIE, cookie)], body).into_response())
}

/// Release the name this browser claimed. It gets the link's token, so it can claim another
/// even if the link changed since.
async fn release(State(state): State<ApiState>, headers: HeaderMap) -> Result<Response, ApiError> {
    let player = admit_player(&state, &headers)?;
    free(&state, player.id)?;
    let secure = state.config.base_url.starts_with("https://");
    let cookie = set_cookie(LINK_COOKIE, &state.config.signup_token, secure);
    let body = Json(view(&state, None)?);
    Ok(([(header::SET_COOKIE, cookie)], body).into_response())
}

/// Drop the claim on player `id`, if any.
fn free(state: &ApiState, id: Uuid) -> Result<(), ApiError> {
    state.data.update_claims(|claims| {
        claims.retain(|c| c.player_id != id);
        Ok(())
    })
}

/// Join the active meetup.
async fn join(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let player = admit_player(&state, &headers)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = active_by_id(&state, &meetup_id)?;
    if let Some(code) = refusal(&meetup, &player) {
        return Err(ApiError::new(StatusCode::CONFLICT, code));
    }
    add_player(&state, &mut meetup, &player)?;
    Ok(Json(view(&state, Some(&player))?))
}

/// Leave the active meetup.
async fn leave(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(meetup_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let player = admit_player(&state, &headers)?;
    let _lock = state.data.lock_meetups();
    let mut meetup = active_by_id(&state, &meetup_id)?;
    remove_player(&state, &mut meetup, &player)?;
    Ok(Json(view(&state, Some(&player))?))
}

/// The meetup `meetup_id`, or a 409 when it is no longer the active one, so a page left open
/// never signs its player up for another meetup.
fn active_by_id(state: &ApiState, meetup_id: &str) -> Result<Meetup, ApiError> {
    let meetup = by_id(state, meetup_id)?;
    match active_meetup(state.data.meetups()?) {
        Some(active) if active.id == meetup.id => Ok(meetup),
        _ => Err(ApiError::new(StatusCode::CONFLICT, "signup_meetup_changed")),
    }
}

/// Why `player` cannot join `meetup`, or leave it once in, as on the callup: signup is over,
/// or a substitute would join with no substitute search open.
fn refusal(meetup: &Meetup, player: &Player) -> Option<&'static str> {
    let joining = !meetup.players.contains(&player.id);
    if !meetup.signup_open() {
        Some("signup_closed")
    } else if joining && player.group == Group::Substitute && !meetup.substitute_search {
        Some("substitute_search_closed")
    } else {
        None
    }
}

/// The page of a browser that claimed `player`: the active meetup; or, with no claim, the
/// club's names, whether each is claimed, and nothing about the meetup.
fn view(state: &ApiState, player: Option<&Player>) -> Result<Value, ApiError> {
    let mut players = state.data.players()?;
    players.sort_by_key(|p| name_order(&p.name));
    let Some(player) = player else {
        let claims = state.data.claims()?;
        let names: Vec<Value> = players
            .iter()
            .map(|p| {
                let claimed = claims.iter().any(|c| c.player_id == p.id);
                json!({ "id": p.id, "name": p.name, "claimed": claimed })
            })
            .collect();
        return Ok(json!({ "player": null, "names": names, "meetup": null }));
    };
    let meetup = active_meetup(state.data.meetups()?).map(|m| meetup_view(&m, player, &players));
    Ok(json!({
        "player": { "id": player.id, "name": player.name }, "names": null, "meetup": meetup,
    }))
}

/// `meetup` as `player` sees it, names in the order they signed up: a substitute sees how
/// many signed up, but only the names of the substitutes.
fn meetup_view(meetup: &Meetup, player: &Player, players: &[Player]) -> Value {
    let signed_up = meetup.players.iter();
    let names: Vec<&str> = signed_up
        .map(|id| players.iter().find(|p| p.id == *id))
        .filter(|p| player.group == Group::Regular || p.is_some_and(|p| p.group == player.group))
        .map(|p| p.map_or(UNKNOWN_PLAYER, |p| p.name.as_str()))
        .collect();
    json!({
        "id": meetup.id, "date": minute(meetup.date.0), "location": meetup.location,
        "count": meetup.players.len(), "capacity": meetup.capacity,
        "names": names,
        "joined": meetup.players.contains(&player.id), "refusal": refusal(meetup, player),
    })
}
