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

//! The stats page API: the stats `/manage` shows, and the season stats image of a
//! finished match, which it downloads and shares with its summary.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::Local;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, ApiState};
use crate::matches::page::finished;
use crate::stats::{Scope, load, png, report_json};
use crate::teams::{season_scope, season_year};

/// The stats routes of the page API.
pub fn router(state: ApiState) -> axum::Router {
    axum::Router::new()
        .route("/api/stats", get(stats))
        .route("/api/matches/{date}/stats.png", get(match_stats_png))
        .with_state(state)
}

/// The season stats image as of the finished match at `date`, as an attachment.
async fn match_stats_png(
    State(state): State<ApiState>,
    Path(date): Path<String>,
) -> Result<Response, ApiError> {
    let meetup = finished(&state, &date)?;
    let png = png(&state, Scope::Season, Some(meetup.date.0)).await?;
    let attachment = format!("attachment; filename=\"stats-{date}.png\"");
    let headers = [
        (header::CONTENT_TYPE, "image/png".to_owned()),
        (header::CONTENT_DISPOSITION, attachment),
    ];
    Ok((headers, png).into_response())
}

/// The query of [`stats`].
#[derive(Deserialize)]
struct Params {
    /// The year the season starts in, such as `2026` for 2026-27.
    season: Option<String>,
}

/// The stats of a season and of all time, and the seasons with finished meetups.
///
/// The season is today's, or the newest with finished meetups when today's has none, unless
/// `season` names one; its stats are as of its last meetup, all time's as of the latest.
async fn stats(
    State(state): State<ApiState>,
    Query(params): Query<Params>,
) -> Result<Json<Value>, ApiError> {
    let meetups = state.data.meetups()?;
    let today = Local::now().date_naive();
    let finished = season_scope(&meetups, today).finished;
    let mut seasons: Vec<i32> = finished
        .iter()
        .map(|m| season_year(m.date.0.date()))
        .collect();
    seasons.sort_unstable_by(|a, b| b.cmp(a));
    seasons.dedup();
    let season = match params.season {
        Some(value) => Some(
            value
                .parse::<i32>()
                .ok()
                .filter(|year| seasons.contains(year))
                .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "not_found"))?,
        ),
        None => seasons
            .iter()
            .copied()
            .find(|year| *year == season_year(today))
            .or(seasons.first().copied()),
    };
    let until = season.and_then(|year| {
        finished
            .iter()
            .filter(|m| season_year(m.date.0.date()) == year)
            .map(|m| m.date.0)
            .max()
    });
    let (season_report, all_time) = (load(&state, until)?, load(&state, None)?);
    Ok(Json(json!({
        "seasons": seasons,
        "season": season,
        "season_stats": report_json(&season_report, Scope::Season),
        "all_time": report_json(&all_time, Scope::AllTime),
    })))
}
