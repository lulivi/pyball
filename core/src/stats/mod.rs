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

//! Stats: the standings, scorers, assisters, chemistry pairs and winning pairs of the
//! season or of all time, as of a meetup, and `GET /api/v1/stats` and `/stats.png`.

pub mod image;
pub mod page;

use std::collections::HashMap;
use std::hash::Hash;

use axum::Json;
use axum::Router;
use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::{Local, NaiveDateTime};
use serde_json::{Value, json};

use crate::api::{ApiError, ApiState};
use crate::data::{DataError, IsoDateTime, LegacyStats, Meetup, Player};
use crate::matches::finished_by_id;
use crate::teams::{season_scope, team_players, winner_index};

/// The stats of a season and of all time, as of the latest meetup they count.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub season: Scoped,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub all_time: Scoped,
    /// The date of the latest finished meetup, if any.
    pub latest_match_date: Option<NaiveDateTime>,
}

/// The stats of one scope: every player in the standings' order, the top 10 chemistry
/// pairs and the top 5 winning pairs.
#[derive(Debug, Clone, PartialEq)]
pub struct Scoped {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub players: Vec<Line>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub chemistry: Vec<Pair>,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub winning_pairs: Vec<Pair>,
}

/// A player's line; a rank change is `None` for a newcomer to that ranking.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub id: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub name: String,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub counts: Counts,
    /// The change in the points ranking since the previous meetup.
    pub points_delta: Option<i64>,
    /// The change in the goals ranking since the previous meetup.
    pub goals_delta: Option<i64>,
    /// The change in the assists ranking since the previous meetup.
    pub assists_delta: Option<i64>,
}

/// A player's record, goals and assists.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Counts {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub goals: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub assists: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub own_goals: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub played: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub wins: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub draws: u32,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    pub losses: u32,
}

/// Two players and how often they combined: a scorer and assistant, or two winners.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    /// The first player's id and name.
    pub a: (String, String),
    /// The second player's id and name.
    pub b: (String, String),
    /// How often they combined.
    pub count: u32,
}

/// Which stats: this season's or all time's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scope {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    Season,
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    AllTime,
}

/// The `/api/v1` stats routes, for [`crate::api::router`] to serve.
pub fn routes() -> Router<ApiState> {
    Router::new()
        .route("/stats", get(stats))
        .route("/stats.png", get(stats_png))
}

/// The stats as of the meetup at `until`, counting the meetups up to it in the season it
/// falls in; as of the latest meetup, in today's season, without it.
pub fn report(
    meetups: &[Meetup],
    players: &[Player],
    legacy: &LegacyStats,
    until: Option<NaiveDateTime>,
) -> Report {
    let meetups: Vec<Meetup> = meetups
        .iter()
        .filter(|m| until.is_none_or(|until| m.date.0 <= until))
        .cloned()
        .collect();
    let today = until.map_or_else(|| Local::now().date_naive(), |u| u.date());
    let scope = season_scope(&meetups, today);
    let names: HashMap<String, &str> = players
        .iter()
        .map(|p| (p.id.to_string(), p.name.as_str()))
        .collect();
    let latest = scope.finished.iter().max_by_key(|m| m.date).copied();
    // Rank changes compare against the meetups before the latest, when there is one.
    let not_latest = |m: &&Meetup| latest.is_some_and(|l| l.id != m.id);
    let prev_season: Vec<&Meetup> = scope.season.iter().copied().filter(not_latest).collect();
    let prev_all: Vec<&Meetup> = scope.finished.iter().copied().filter(not_latest).collect();
    let (prev_season, prev_all) = (
        latest.map(|_| prev_season.as_slice()),
        latest.map(|_| prev_all.as_slice()),
    );
    let since = Some(scope.start);
    Report {
        season: scoped(&scope.season, &names, prev_season, legacy, since),
        all_time: scoped(&scope.finished, &names, prev_all, legacy, None),
        latest_match_date: latest.map(|m| m.date.0),
    }
}

/// The scope a `scope` query names, `season` by default, or its 422.
pub fn scope(value: Option<&str>) -> Result<Scope, ApiError> {
    match value {
        None | Some("season") => Ok(Scope::Season),
        Some("alltime") => Ok(Scope::AllTime),
        Some(_) => Err(ApiError::invalid_query(
            "query",
            "scope",
            "Input should be 'season' or 'alltime'",
            "literal_error",
        )),
    }
}

/// The image of `scope` of the stats as of the meetup at `until`, as [`report`] counts
/// them, drawn off the async runtime.
pub async fn png(
    state: &ApiState,
    scope: Scope,
    until: Option<NaiveDateTime>,
) -> Result<Vec<u8>, ApiError> {
    let report = load(state, until)?;
    let locale = state.config.locale.clone();
    let render = move || image::render(&report, scope, &locale);
    Ok(tokio::task::spawn_blocking(render)
        .await
        .expect("the stats image renders"))
}

/// The stats of the club's `data/`, as [`report`] counts them.
pub fn load(state: &ApiState, until: Option<NaiveDateTime>) -> Result<Report, DataError> {
    let (meetups, players) = (state.data.meetups()?, state.data.players()?);
    Ok(report(
        &meetups,
        &players,
        &state.data.legacy_stats()?,
        until,
    ))
}

impl Report {
    /// The stats of `scope`.
    pub fn scoped(&self, scope: Scope) -> &Scoped {
        match scope {
            Scope::Season => &self.season,
            Scope::AllTime => &self.all_time,
        }
    }
}

impl Counts {
    /// League points: 3 a win, 1 a draw.
    pub fn points(&self) -> u32 {
        self.wins * 3 + self.draws
    }
}

/// Return the stats of this season or of all time.
///
/// With `until`, a meetup id: as of that meetup, counting only the meetups up to it, in
/// the season it falls in.
async fn stats(
    State(state): State<ApiState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Result<Json<Value>, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let query: Vec<(String, String)> =
        serde_urlencoded::from_str(query.as_deref().unwrap_or("")).unwrap_or_default();
    let last = |name: &str| {
        query
            .iter()
            .rev()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    let scope = scope(last("scope"))?;
    let until = match last("until") {
        Some(id) => Some(finished_by_id(&state, id)?.date.0),
        None => None,
    };
    let report = load(&state, until)?;
    Ok(Json(report_json(&report, scope)))
}

/// Render the stats image of this season or of all time.
async fn stats_png(
    State(state): State<ApiState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Result<Response, ApiError> {
    state.credentials.require(&headers, Some("meetups:read"))?;
    let query: Vec<(String, String)> =
        serde_urlencoded::from_str(query.as_deref().unwrap_or("")).unwrap_or_default();
    let value = query.iter().rev().find(|(k, _)| k == "scope");
    let scope = scope(value.map(|(_, v)| v.as_str()))?;
    let png = png(&state, scope, None).await?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png).into_response())
}

/// The `StatsOut` of one scope of `report`.
fn report_json(report: &Report, scope: Scope) -> Value {
    let scoped = report.scoped(scope);
    let players: Vec<Value> = scoped
        .players
        .iter()
        .map(|p| {
            let c = &p.counts;
            json!({
                "player_id": p.id, "name": p.name, "matches_played": c.played,
                "wins": c.wins, "draws": c.draws, "losses": c.losses, "points": c.points(),
                "goals": c.goals, "assists": c.assists, "own_goals": c.own_goals,
                "points_rank_delta": p.points_delta, "goals_rank_delta": p.goals_delta,
                "assists_rank_delta": p.assists_delta,
            })
        })
        .collect();
    let pairs = |pairs: &[Pair], a: &str, b: &str| -> Vec<Value> {
        pairs
            .iter()
            .map(|p| {
                json!({
                    format!("{a}_id"): p.a.0, format!("{a}_name"): p.a.1,
                    format!("{b}_id"): p.b.0, format!("{b}_name"): p.b.1, "count": p.count,
                })
            })
            .collect()
    };
    json!({
        "scope": match scope { Scope::Season => "season", Scope::AllTime => "alltime" },
        "latest_match_date": report.latest_match_date.map(IsoDateTime),
        "players": players,
        "chemistry": pairs(&scoped.chemistry, "scorer", "assistant"),
        "winning_pairs": pairs(&scoped.winning_pairs, "player_a", "player_b"),
    })
}

/// The stats of `meetups`; with `prev`, the meetups before the latest, rank changes too.
fn scoped(
    meetups: &[&Meetup],
    names: &HashMap<String, &str>,
    prev: Option<&[&Meetup]>,
    legacy: &LegacyStats,
    since: Option<NaiveDateTime>,
) -> Scoped {
    let name = |id: &str| names.get(id).map_or(id.to_owned(), |n| (*n).to_owned());
    let tally = aggregate(meetups, legacy, since);
    let mut players: Vec<Line> = tally
        .counts
        .items
        .iter()
        .map(|(id, counts)| Line {
            id: id.clone(),
            name: name(id),
            counts: *counts,
            points_delta: None,
            goals_delta: None,
            assists_delta: None,
        })
        .collect();
    players.sort_by(|x, y| {
        let key = |l: &Line| (-(l.counts.points() as i64), l.counts.played);
        key(x).cmp(&key(y)).then_with(|| x.name.cmp(&y.name))
    });
    if let Some(prev) = prev {
        apply_deltas(&mut players, &aggregate(prev, legacy, since).counts, &name);
    }
    let pair = |(a, b): &(String, String), count: &u32| Pair {
        a: (a.clone(), name(a)),
        b: (b.clone(), name(b)),
        count: *count,
    };
    Scoped {
        players,
        chemistry: top(&tally.chemistry, 10, &pair),
        winning_pairs: top(&tally.winning, 5, &pair),
    }
}

/// Set each line's rank change in points, goals and assists against `prev`.
fn apply_deltas(
    players: &mut [Line],
    prev: &Ordered<String, Counts>,
    name: &impl Fn(&str) -> String,
) {
    type Get = fn(&Counts) -> u32;
    type Delta = fn(&mut Line) -> &mut Option<i64>;
    let rankings: [(Get, bool, Delta); 3] = [
        (|c| c.points(), true, |l| &mut l.points_delta),
        (|c| c.goals, false, |l| &mut l.goals_delta),
        (|c| c.assists, false, |l| &mut l.assists_delta),
    ];
    for (value, by_played, delta) in rankings {
        let key = |counts: &Counts, name: String| {
            let played = if by_played { counts.played } else { 0 };
            (-(value(counts) as i64), played, name)
        };
        let mut before: Vec<(_, &String)> = prev
            .items
            .iter()
            .filter(|(_, c)| value(c) > 0)
            .map(|(id, c)| (key(c, name(id)), id))
            .collect();
        before.sort_by(|x, y| x.0.cmp(&y.0));
        let rank: HashMap<&String, i64> = before
            .iter()
            .enumerate()
            .map(|(i, (_, id))| (*id, i as i64 + 1))
            .collect();
        let mut now: Vec<usize> = (0..players.len())
            .filter(|&i| value(&players[i].counts) > 0)
            .collect();
        now.sort_by_key(|&i| key(&players[i].counts, players[i].name.clone()));
        for (position, i) in now.into_iter().enumerate() {
            if let Some(was) = rank.get(&players[i].id) {
                *delta(&mut players[i]) = Some(was - (position as i64 + 1));
            }
        }
    }
}

/// The `n` pairs counted most, ties in the order they were first counted.
fn top(
    counts: &Ordered<(String, String), u32>,
    n: usize,
    pair: &impl Fn(&(String, String), &u32) -> Pair,
) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = counts.items.iter().map(|(k, c)| pair(k, c)).collect();
    pairs.sort_by_key(|p| std::cmp::Reverse(p.count));
    pairs.truncate(n);
    pairs
}

/// What [`aggregate`] counts, each in the order first counted.
struct Tally {
    /// Every player's counts, by id.
    counts: Ordered<String, Counts>,
    /// Goals each scorer and assistant combined in, by pair of ids.
    chemistry: Ordered<(String, String), u32>,
    /// Wins each pair of teammates shared, by pair of ids.
    winning: Ordered<(String, String), u32>,
}

/// Count every player's record, goals and assists, the goals each scorer and assistant
/// combined for, and the wins each pair of teammates shared in `meetups`; with the legacy
/// assists since `since`, for players who have a line or any such assist.
fn aggregate(meetups: &[&Meetup], legacy: &LegacyStats, since: Option<NaiveDateTime>) -> Tally {
    let mut tally = Tally {
        counts: Ordered::default(),
        chemistry: Ordered::default(),
        winning: Ordered::default(),
    };
    for meetup in meetups {
        for game in &meetup.matches {
            let Some(result) = &game.result else { continue };
            let winner = winner_index(result);
            for (i, name) in game.teams_playing.iter().enumerate() {
                for id in team_players(meetup, name) {
                    let counts = tally.counts.entry(id.to_string());
                    counts.played += 1;
                    match winner {
                        Some(w) if w == i => counts.wins += 1,
                        None => counts.draws += 1,
                        Some(_) => counts.losses += 1,
                    }
                }
            }
            for goal in &result.events {
                let scorer = goal.scorer_id.to_string();
                let counts = tally.counts.entry(scorer.clone());
                if goal.is_own_goal {
                    counts.own_goals += 1;
                    continue;
                }
                counts.goals += 1;
                let Some(assistant) = goal.assistant_id else {
                    continue;
                };
                let assistant = assistant.to_string();
                tally.counts.entry(assistant.clone()).assists += 1;
                *tally.chemistry.entry((scorer, assistant)) += 1;
            }
        }
    }
    for (id, counts) in &mut tally.counts.items {
        counts.assists += legacy.assists(id, since);
    }
    let mut legacy_ids: Vec<&String> = legacy.players.keys().collect();
    legacy_ids.sort();
    for id in legacy_ids {
        let assists = legacy.assists(id, since);
        if assists > 0 && !tally.counts.index.contains_key(id) {
            tally.counts.entry(id.clone()).assists = assists;
        }
    }
    for meetup in meetups {
        for game in &meetup.matches {
            let Some(result) = &game.result else { continue };
            let Some(winner) = winner_index(result) else {
                continue;
            };
            let team = team_players(meetup, &game.teams_playing[winner]);
            for (i, x) in team.iter().enumerate() {
                for y in &team[i + 1..] {
                    let (x, y) = (x.to_string(), y.to_string());
                    let key = if x <= y { (x, y) } else { (y, x) };
                    *tally.winning.entry(key) += 1;
                }
            }
        }
    }
    tally
}

/// A map that keeps its keys in the order they were first added.
struct Ordered<K, V> {
    /// Each key's position in `items`.
    index: HashMap<K, usize>,
    /// The keys and their values, in the order the keys were first added.
    items: Vec<(K, V)>,
}

impl<K, V> Default for Ordered<K, V> {
    fn default() -> Self {
        Self {
            index: HashMap::new(),
            items: Vec::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, V: Default> Ordered<K, V> {
    /// The value of `key`, added as the default if the key is new.
    fn entry(&mut self, key: K) -> &mut V {
        let next = self.items.len();
        let i = *self.index.entry(key.clone()).or_insert(next);
        if i == next {
            self.items.push((key, V::default()));
        }
        &mut self.items[i].1
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use uuid::Uuid;

    use super::*;
    use crate::data::{Match, MatchResult, Team};

    fn drawn(day: u32) -> Meetup {
        let date = NaiveDate::from_ymd_opt(2026, 11, day).unwrap();
        let mut meetup = Meetup::new(date.and_hms_opt(20, 0, 0).unwrap(), "Campo".into(), 2);
        let team = |name: &str, id: u128| Team {
            name: name.into(),
            players: vec![Uuid::from_u128(id)],
            goalkeeper: None,
        };
        meetup.teams = Some(vec![team("A", 1), team("B", 2)]);
        meetup.matches = vec![Match {
            teams_playing: ["A".into(), "B".into()],
            result: Some(MatchResult {
                score_a: 1,
                score_b: 1,
                events: vec![],
            }),
        }];
        meetup.closed = true;
        meetup
    }

    #[test]
    fn a_draw_is_a_point_each_and_no_winning_pair() {
        let meetups = [drawn(4), drawn(11)];
        let report = report(&meetups, &[], &LegacyStats::default(), None);
        let lines: Vec<_> = report.all_time.players.iter().map(|l| &l.counts).collect();
        assert!(
            lines
                .iter()
                .all(|c| (c.played, c.draws, c.points()) == (2, 2, 2))
        );
        assert_eq!(report.all_time.players[0].points_delta, Some(0));
        assert!(report.all_time.winning_pairs.is_empty());
    }
}
