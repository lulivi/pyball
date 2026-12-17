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
//! The balanced algorithm, `balanced`: teams balanced by each player's history.
//!
//! Each player gets a [0, 1] strength from their goals, assists and win rate per match,
//! blending this season's with all time's: the more matches this season, the more it counts;
//! a skill level the club set by hand counts as much as those stats. Players in goal are dealt first, one per team, by a lottery favouring those who
//! concede least.
//!
//! Two teams: every split, or a sample of them for big rosters, is scored by strength
//! imbalance (goalkeepers included), by the strongest players sitting together, by keeping pairs that often won together, and by outfield position
//! imbalance; the teams are drawn from a pool of the cheapest splits, so making them again
//! gives different, still balanced teams. Three teams: a draft, the smallest team picking
//! next by a lottery that favours strong players and positions the team lacks.

use std::collections::{HashMap, HashSet};

use axum::http::StatusCode;
use chrono::NaiveDateTime;
use rand::Rng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;
use rand::seq::{IndexedRandom, SliceRandom};
use serde_json::json;
use uuid::Uuid;

use crate::api::ApiError;
use crate::data::{LegacyStats, Meetup, Position};
use crate::teams::{self, Assignment, History, team_players, winner_index};

/// The season matches that give this season's stats as much say as all time's.
const SEASON_HALF_WEIGHT: f64 = 8.0;
/// How much an uneven spread of positions weighs in a split's cost.
const POSITION_WEIGHT: f64 = 0.15;
/// The positions spread evenly across the teams.
const OUTFIELD: [Position; 3] = [
    Position::Defensa,
    Position::Centrocampista,
    Position::Delantero,
];
/// How much a player's skill level counts against their stats in their score.
const SKILL_WEIGHT: f64 = 0.5;
/// The weight of goals per match in a player's score.
const W_GOALS: f64 = 0.50;
/// The weight of assists per match in a player's score.
const W_ASSISTS: f64 = 0.40;
/// The weight of wins per match in a player's score.
const W_WINS: f64 = 0.10;
/// How much an uneven spread of the strongest players weighs in a split's cost.
const STAR_WEIGHT: f64 = 0.3;
/// How much repeating pairs that won together weighs in a split's cost.
const PAIR_WEIGHT: f64 = 1.0;
/// The most players whose every split is tried; above, splits are sampled.
const MAX_EXHAUSTIVE_PLAYERS: usize = 18;
/// The splits sampled for a bigger roster.
const SAMPLED_CANDIDATES: usize = 3000;
/// The most random splits drawn to find [`SAMPLED_CANDIDATES`] distinct ones.
const MAX_SAMPLE_ATTEMPTS: usize = 10 * SAMPLED_CANDIDATES;
/// The fewest cheapest splits a split is drawn from.
const MIN_SELECTION_POOL: usize = 8;
/// The most cheapest splits a split is drawn from.
const MAX_SELECTION_POOL: usize = 24;
/// The share of every split drawn from, between the two bounds above.
const SELECTION_POOL_FRACTION: f64 = 0.15;
/// How far above the cheapest a split's cost may be to be drawn.
const COST_EPSILON: f64 = 0.20;
/// How flat the draw among the cheapest splits is: higher favours the cheapest less.
const WEIGHTED_PICK_TEMPERATURE: f64 = 0.08;
/// How flat the lottery of a draft pick is: higher favours the top ranks less.
const DRAFT_PICK_TEMPERATURE: f64 = 1.5;
/// How much likelier a draft pick is for a player of a position their team lacks.
const POSITION_FIT_BOOST: f64 = 3.0;

/// Each player's usual position, by id.
type Positions = HashMap<Uuid, Option<Position>>;
/// Each rated player's skill level, 1 to 5, by id.
type Skills = HashMap<Uuid, u8>;
/// Each player's score, by id.
type Scores = HashMap<Uuid, f64>;
/// Wins shared by each pair of players, by pair of ids.
type PairCounts = HashMap<(String, String), u32>;
/// Two teams' players.
type Split = (Vec<Uuid>, Vec<Uuid>);

/// Deal `players` to `count` balanced teams, goalkeepers first; the refusal `/manage`
/// shows if too few are left to split.
pub fn assign<R: Rng + ?Sized>(
    players: &[Uuid],
    count: usize,
    history: &History,
    rng: &mut R,
) -> Result<Vec<Assignment>, ApiError> {
    let scope = teams::season_scope(history.meetups, history.today);
    let skills: Skills = history
        .players
        .iter()
        .filter_map(|p| p.skill.map(|level| (p.id, level)))
        .collect();
    let positions = teams::positions(players, history.players);
    let candidates: Vec<Uuid> = players
        .iter()
        .copied()
        .filter(|id| positions[id] == Some(Position::Portero))
        .collect();
    let keeper_scores = goalkeeper_scores(&candidates, &scope.season, &scope.finished);
    let (keepers, rest) = assign_goalkeepers(players, &candidates, &keeper_scores, count, rng);
    let initial: Vec<usize> = keepers.iter().map(|k| usize::from(k.is_some())).collect();
    let scores = player_scores(
        &rest,
        &scope.season,
        &scope.finished,
        history.legacy,
        scope.start,
        &skills,
    );
    let groups = if count == 2 {
        let counts = winning_pair_counts(&scope.finished);
        let held: Vec<f64> = keepers
            .iter()
            .map(|k| k.map_or(0.0, |k| keeper_scores.get(&k).copied().unwrap_or(0.5)))
            .collect();
        let (a, b) = optimize(&rest, &scores, &counts, &positions, (&initial, &held), rng)?;
        vec![a, b]
    } else {
        draft(&rest, &scores, count, &positions, &initial, rng)
    };
    Ok(groups
        .into_iter()
        .zip(keepers)
        .map(|(group, keeper)| Assignment {
            players: keeper.into_iter().chain(group).collect(),
            goalkeeper: keeper,
        })
        .collect())
}

/// Split `ids` in two teams drawn from a pool of the cheapest splits; `initial` counts the
/// members each team already has, so their final sizes differ by at most one, and `held`
/// is the strength they bring.
fn optimize<R: Rng + ?Sized>(
    ids: &[Uuid],
    scores: &Scores,
    counts: &PairCounts,
    positions: &Positions,
    (initial, held): (&[usize], &[f64]),
    rng: &mut R,
) -> Result<Split, ApiError> {
    if ids.len() < 2 {
        return Err(
            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "players_missing")
                .with(json!({ "needed": 2 })),
        );
    }
    let splits = if ids.len() <= MAX_EXHAUSTIVE_PLAYERS {
        unique_splits(ids, initial)
    } else {
        sampled_splits(ids, initial, rng)
    };
    let max_pair_wins = counts.values().copied().max().unwrap_or(0);
    let stars = top_players(ids, scores);
    let mut candidates: Vec<(f64, Split)> = splits
        .into_iter()
        .map(|split| {
            let cost = cost(
                &split,
                scores,
                counts,
                max_pair_wins,
                positions,
                &stars,
                held,
            );
            (cost, split)
        })
        .collect();
    let pool = selection_pool(&mut candidates);
    Ok(weighted_choice(pool, rng))
}

/// The strength of each of `ids` in [0, 1]; those with no history get the mean.
fn player_scores(
    ids: &[Uuid],
    season: &[&Meetup],
    all: &[&Meetup],
    legacy: &LegacyStats,
    season_start: NaiveDateTime,
    skills: &Skills,
) -> Scores {
    let mut known: Vec<(Uuid, [f64; 3])> = vec![];
    for &id in ids {
        let (played, recent) = player_stats(id, season, legacy, Some(season_start));
        let (total, long) = player_stats(id, all, legacy, None);
        if total > 0 {
            let w = season_weight(played);
            known.push((
                id,
                std::array::from_fn(|i| w * recent[i] + (1.0 - w) * long[i]),
            ));
        }
    }
    let column = |i: usize| normalize(&known.iter().map(|(_, r)| r[i]).collect::<Vec<_>>());
    let (goals, assists, wins) = (column(0), column(1), column(2));
    let stats: Scores = known
        .iter()
        .enumerate()
        .map(|(i, (id, _))| {
            let score = goals[i] * W_GOALS + assists[i] * W_ASSISTS + wins[i] * W_WINS;
            (*id, score)
        })
        .collect();
    let mean = if stats.is_empty() {
        0.5
    } else {
        mean_of(&stats, ids)
    };
    ids.iter()
        .map(|id| {
            let level = skills.get(id).map(|l| f64::from(l - 1) / 4.0);
            let score = match (stats.get(id).copied(), level) {
                (Some(stat), Some(level)) => SKILL_WEIGHT * level + (1.0 - SKILL_WEIGHT) * stat,
                (Some(only), None) | (None, Some(only)) => only,
                (None, None) => mean,
            };
            (*id, score)
        })
        .collect()
}

/// The score in [0, 1] of each goalkeeper candidate, higher for fewer goals conceded per
/// match in goal; those who never played in goal get the mean.
fn goalkeeper_scores(ids: &[Uuid], season: &[&Meetup], all: &[&Meetup]) -> Scores {
    let mut known: Vec<(Uuid, f64)> = vec![];
    for &id in ids {
        let (played, conceded) = goalkeeper_stats(id, season);
        let (total, all_conceded) = goalkeeper_stats(id, all);
        if total > 0 {
            let rate = |n: u32, played: u32| f64::from(n) / f64::from(played.max(1));
            let w = season_weight(played);
            let blend = w * rate(conceded, played) + (1.0 - w) * rate(all_conceded, total);
            known.push((id, blend));
        }
    }
    if known.is_empty() {
        return ids.iter().map(|id| (*id, 0.5)).collect();
    }
    let normalized = normalize(&known.iter().map(|(_, avg)| *avg).collect::<Vec<_>>());
    let known: Scores = known
        .iter()
        .zip(normalized)
        .map(|((id, _), n)| (*id, 1.0 - n))
        .collect();
    let mean = mean_of(&known, ids);
    ids.iter()
        .map(|id| (*id, known.get(id).copied().unwrap_or(mean)))
        .collect()
}

/// How much of a player's rating this season's `played` matches give, the rest all time's.
fn season_weight(played: u32) -> f64 {
    let played = f64::from(played);
    played / (played + SEASON_HALF_WEIGHT)
}

/// The mean of `scores`, summed in the order of `ids` they were made in.
fn mean_of(scores: &Scores, ids: &[Uuid]) -> f64 {
    let values: Vec<f64> = ids
        .iter()
        .filter_map(|id| scores.get(id).copied())
        .collect();
    values.iter().sum::<f64>() / values.len() as f64
}

/// The cheapest candidates, sorted: those within [`COST_EPSILON`] of the best, at least
/// [`MIN_SELECTION_POOL`] and at most a fraction of all.
fn selection_pool(candidates: &mut [(f64, Split)]) -> &[(f64, Split)] {
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let best = candidates[0].0;
    let fraction = (candidates.len() as f64 * SELECTION_POOL_FRACTION) as usize;
    let target = MAX_SELECTION_POOL.min(MIN_SELECTION_POOL.max(fraction));
    let close = candidates
        .iter()
        .take_while(|c| c.0 <= best + COST_EPSILON)
        .count();
    &candidates[..close
        .max(MIN_SELECTION_POOL)
        .min(target)
        .min(candidates.len())]
}

/// A candidate drawn favouring the cheaper ones without always taking the cheapest.
fn weighted_choice<R: Rng + ?Sized>(candidates: &[(f64, Split)], rng: &mut R) -> Split {
    let best = candidates[0].0;
    let weights = candidates
        .iter()
        .map(|(cost, _)| (-(cost - best) / WEIGHTED_PICK_TEMPERATURE).exp());
    let index = WeightedIndex::new(weights).expect("positive weights");
    candidates[index.sample(rng)].1.clone()
}

/// Up to [`SAMPLED_CANDIDATES`] distinct random splits, for rosters too big to try all.
fn sampled_splits<R: Rng + ?Sized>(ids: &[Uuid], initial: &[usize], rng: &mut R) -> Vec<Split> {
    let size_a = team_a_size(ids.len(), initial);
    let mut splits = vec![];
    let mut seen: HashSet<Vec<Uuid>> = HashSet::new();
    for _ in 0..MAX_SAMPLE_ATTEMPTS {
        if splits.len() >= SAMPLED_CANDIDATES {
            break;
        }
        let mut players = ids.to_vec();
        players.shuffle(rng);
        let (a, b) = players.split_at(size_a);
        let (key, mirror) = (sorted(a), sorted(b));
        if seen.contains(&key) || seen.contains(&mirror) {
            continue;
        }
        seen.insert(key);
        splits.push((a.to_vec(), b.to_vec()));
    }
    splits
}

/// The size of team A's share so that, with `initial` members already, the final sizes
/// differ by at most one.
fn team_a_size(remaining: usize, initial: &[usize]) -> usize {
    let total = remaining + initial[0] + initial[1];
    let target = (total / 2) as isize - initial[0] as isize;
    let lower = usize::from(remaining > 0) as isize;
    lower.max((remaining as isize).min(target)) as usize
}

/// Every split of `ids` in two, a split and its mirror counted once.
fn unique_splits(ids: &[Uuid], initial: &[usize]) -> Vec<Split> {
    let size_a = team_a_size(ids.len(), initial);
    if size_a == 0 {
        return vec![];
    }
    let split = |a: Vec<Uuid>| {
        let b = ids.iter().copied().filter(|id| !a.contains(id)).collect();
        (a, b)
    };
    if size_a == ids.len() - size_a {
        combinations(&ids[1..], size_a - 1)
            .into_iter()
            .map(|rest| split([vec![ids[0]], rest].concat()))
            .collect()
    } else {
        combinations(ids, size_a).into_iter().map(split).collect()
    }
}

/// The `k`-combinations of `items`, in lexicographic order of positions.
fn combinations(items: &[Uuid], k: usize) -> Vec<Vec<Uuid>> {
    let n = items.len();
    if k > n {
        return vec![];
    }
    let mut indices: Vec<usize> = (0..k).collect();
    let mut all = vec![indices.iter().map(|&i| items[i]).collect()];
    loop {
        let Some(i) = (0..k).rev().find(|&i| indices[i] != i + n - k) else {
            return all;
        };
        indices[i] += 1;
        for j in i + 1..k {
            indices[j] = indices[j - 1] + 1;
        }
        all.push(indices.iter().map(|&i| items[i]).collect());
    }
}

/// A split's cost: its strength imbalance, the pairs it keeps that often won together, and
/// its outfield position imbalance.
fn cost(
    (a, b): &Split,
    scores: &Scores,
    counts: &PairCounts,
    max_pair_wins: u32,
    positions: &Positions,
    stars: &HashSet<Uuid>,
    held: &[f64],
) -> f64 {
    let strength = |team: &[Uuid]| -> f64 {
        team.iter()
            .map(|id| scores.get(id).copied().unwrap_or(0.5))
            .sum()
    };
    let balance = (strength(a) + held[0] - strength(b) - held[1]).abs();
    let pairs = pair_repeat_penalty(a, b, counts, max_pair_wins);
    let position = if positions.is_empty() {
        0.0
    } else {
        position_imbalance(a, b, positions)
    };
    let spread = if stars.is_empty() {
        0.0
    } else {
        let held = |team: &[Uuid]| team.iter().filter(|id| stars.contains(id)).count() as f64;
        (held(a) - held(b)).abs() / stars.len() as f64
    };
    balance + PAIR_WEIGHT * pairs + POSITION_WEIGHT * position + STAR_WEIGHT * spread
}

/// The strongest fifth of `ids` by score, at least two when there are that many.
fn top_players(ids: &[Uuid], scores: &Scores) -> HashSet<Uuid> {
    let mut ranked = ids.to_vec();
    ranked.sort_by(|a, b| scores[b].total_cmp(&scores[a]));
    ranked.into_iter().take((ids.len() / 5).max(2)).collect()
}

/// The mean share, of the most wins any pair shares, of the wins each pair of teammates
/// shares.
fn pair_repeat_penalty(a: &[Uuid], b: &[Uuid], counts: &PairCounts, max_pair_wins: u32) -> f64 {
    if max_pair_wins == 0 {
        return 0.0;
    }
    let (mut repeated, mut pairs) = (0.0, 0u32);
    for team in [a, b] {
        for (i, x) in team.iter().enumerate() {
            for y in &team[i + 1..] {
                let wins = counts.get(&pair_key(x, y)).copied().unwrap_or(0);
                repeated += f64::from(wins) / f64::from(max_pair_wins);
                pairs += 1;
            }
        }
    }
    if pairs == 0 {
        0.0
    } else {
        repeated / f64::from(pairs)
    }
}

/// How unevenly the two teams hold each outfield position, over all outfield players.
fn position_imbalance(a: &[Uuid], b: &[Uuid], positions: &Positions) -> f64 {
    let count = |team: &[Uuid], position: Position| -> i64 {
        team.iter()
            .filter(|id| positions.get(id).copied().flatten() == Some(position))
            .count() as i64
    };
    let total: i64 = OUTFIELD.iter().map(|&p| count(a, p) + count(b, p)).sum();
    if total == 0 {
        return 0.0;
    }
    let differences: i64 = OUTFIELD
        .iter()
        .map(|&p| (count(a, p) - count(b, p)).abs())
        .sum();
    differences as f64 / total as f64
}

/// `values` scaled to [0, 1]; all 0.5 when they are all equal.
fn normalize(values: &[f64]) -> Vec<f64> {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if max == min {
        return vec![0.5; values.len()];
    }
    values.iter().map(|v| (v - min) / (max - min)).collect()
}

/// The matches `id` played in `meetups`, and their goals, assists and wins per match;
/// with `legacy`, the assists tracked before PyBall since `since` count too.
fn player_stats(
    id: Uuid,
    meetups: &[&Meetup],
    legacy: &LegacyStats,
    since: Option<NaiveDateTime>,
) -> (u32, [f64; 3]) {
    let (mut goals, mut assists, mut wins, mut played) = (0, 0, 0, 0);
    for meetup in meetups {
        for game in &meetup.matches {
            let Some(result) = &game.result else { continue };
            for (i, name) in game.teams_playing.iter().enumerate() {
                if team_players(meetup, name).contains(&id) {
                    played += 1;
                    if winner_index(result) == Some(i) {
                        wins += 1;
                    }
                }
            }
            for goal in &result.events {
                if goal.scorer_id == id {
                    goals += 1;
                }
                if goal.assistant_id == Some(id) {
                    assists += 1;
                }
            }
        }
    }
    if played > 0 {
        assists += legacy.assists(&id.to_string(), since);
    }
    if played == 0 {
        return (0, [0.0; 3]);
    }
    let per_match = |n: u32| f64::from(n) / f64::from(played);
    (
        played,
        [per_match(goals), per_match(assists), per_match(wins)],
    )
}

/// The matches `id` played as their team's goalkeeper in `meetups`, and the goals
/// conceded in them.
fn goalkeeper_stats(id: Uuid, meetups: &[&Meetup]) -> (u32, u32) {
    let (mut played, mut conceded) = (0, 0);
    for meetup in meetups {
        let team = meetup
            .teams
            .iter()
            .flatten()
            .find(|t| t.goalkeeper == Some(id));
        let Some(team) = team else { continue };
        for game in &meetup.matches {
            let Some(result) = &game.result else { continue };
            let Some(index) = game.teams_playing.iter().position(|n| *n == team.name) else {
                continue;
            };
            conceded += if index == 0 {
                result.score_b
            } else {
                result.score_a
            };
            played += 1;
        }
    }
    (played, conceded)
}

/// The number of wins each pair of teammates shared in `meetups`.
fn winning_pair_counts(meetups: &[&Meetup]) -> PairCounts {
    let mut counts = PairCounts::new();
    for meetup in meetups {
        for game in &meetup.matches {
            let Some(result) = &game.result else { continue };
            let Some(winner) = winner_index(result) else {
                continue;
            };
            let team = team_players(meetup, &game.teams_playing[winner]);
            for (i, x) in team.iter().enumerate() {
                for y in &team[i + 1..] {
                    *counts.entry(pair_key(x, y)).or_default() += 1;
                }
            }
        }
    }
    counts
}

/// The two ids of a pair as text, the smaller first.
fn pair_key(x: &Uuid, y: &Uuid) -> (String, String) {
    let (x, y) = (x.to_string(), y.to_string());
    if x <= y { (x, y) } else { (y, x) }
}

/// Deal the goalkeeper candidates one per team, in a shuffled order of teams, by a
/// lottery favouring the best scored; the players left, in their order, play outfield.
fn assign_goalkeepers<R: Rng + ?Sized>(
    players: &[Uuid],
    candidates: &[Uuid],
    scores: &Scores,
    count: usize,
    rng: &mut R,
) -> (Vec<Option<Uuid>>, Vec<Uuid>) {
    let mut candidates = candidates.to_vec();
    let score = |id: &Uuid| scores.get(id).copied().unwrap_or(0.5);
    candidates.sort_by(|a, b| score(b).total_cmp(&score(a)));
    let mut order: Vec<usize> = (0..count).collect();
    order.shuffle(rng);
    let mut keepers = vec![None; count];
    for team in order {
        if candidates.is_empty() {
            break;
        }
        let weights = rank_weights(candidates.len());
        keepers[team] = Some(lottery_pick(&mut candidates, &weights, rng));
    }
    let rest = players
        .iter()
        .copied()
        .filter(|id| !keepers.contains(&Some(*id)))
        .collect();
    (keepers, rest)
}

/// Deal `ids` to `count` teams: the smallest team, counting `initial` members, picks next,
/// a tie broken at random, by a lottery favouring the strongest left and, when positions
/// are known, the outfield positions it lacks.
fn draft<R: Rng + ?Sized>(
    ids: &[Uuid],
    scores: &Scores,
    count: usize,
    positions: &Positions,
    initial: &[usize],
    rng: &mut R,
) -> Vec<Vec<Uuid>> {
    let score = |id: &Uuid| scores.get(id).copied().unwrap_or(0.5);
    let mut remaining = ids.to_vec();
    remaining.sort_by(|a, b| score(b).total_cmp(&score(a)));
    let mut teams: Vec<Vec<Uuid>> = vec![vec![]; count];
    while !remaining.is_empty() {
        let totals: Vec<usize> = (0..count).map(|i| teams[i].len() + initial[i]).collect();
        let smallest = *totals.iter().min().unwrap();
        let tied: Vec<usize> = (0..count).filter(|&i| totals[i] == smallest).collect();
        let index = *tied.choose(rng).unwrap();
        let weights = position_fit(
            rank_weights(remaining.len()),
            &remaining,
            &teams[index],
            positions,
        );
        teams[index].push(lottery_pick(&mut remaining, &weights, rng));
    }
    teams
}

/// `weights` of `remaining`, boosted for outfield players of a position `team` lacks.
fn position_fit(
    weights: Vec<f64>,
    remaining: &[Uuid],
    team: &[Uuid],
    positions: &Positions,
) -> Vec<f64> {
    if positions.is_empty() {
        return weights;
    }
    let position = |id: &Uuid| positions.get(id).copied().flatten();
    let held: Vec<Option<Position>> = team.iter().map(position).collect();
    weights
        .into_iter()
        .zip(remaining)
        .map(|(w, id)| {
            let p = position(id);
            let lacks = p.is_some_and(|p| OUTFIELD.contains(&p)) && !held.contains(&p);
            if lacks { w * POSITION_FIT_BOOST } else { w }
        })
        .collect()
}

/// Lottery weights for a ranked list, falling with the rank.
fn rank_weights(count: usize) -> Vec<f64> {
    (0..count)
        .map(|rank| 1.0 / (rank as f64 + DRAFT_PICK_TEMPERATURE))
        .collect()
}

/// Draw one of `candidates` by `weights` and take it out.
fn lottery_pick<R: Rng + ?Sized>(candidates: &mut Vec<Uuid>, weights: &[f64], rng: &mut R) -> Uuid {
    let index = WeightedIndex::new(weights).expect("positive weights");
    candidates.remove(index.sample(rng))
}

/// `ids`, sorted.
fn sorted(ids: &[Uuid]) -> Vec<Uuid> {
    let mut ids = ids.to_vec();
    ids.sort();
    ids
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;
    use crate::data::{Group, Player};

    fn ids(n: u128) -> Vec<Uuid> {
        (1..=n).map(Uuid::from_u128).collect()
    }

    #[test]
    fn team_a_takes_the_share_that_evens_the_final_sizes() {
        assert_eq!(team_a_size(10, &[0, 0]), 5);
        assert_eq!(team_a_size(9, &[1, 0]), 4);
        assert_eq!(team_a_size(9, &[0, 1]), 5);
        assert_eq!(team_a_size(8, &[1, 1]), 4);
    }

    #[test]
    fn every_split_is_tried_once_without_its_mirror() {
        let even = unique_splits(&ids(10), &[0, 0]);
        assert_eq!(even.len(), 126);
        assert!(even.iter().all(|(a, _)| a[0] == Uuid::from_u128(1)));
        let odd = unique_splits(&ids(9), &[0, 0]);
        assert_eq!(odd.len(), 126);
        let distinct: HashSet<Vec<Uuid>> = odd.iter().map(|(a, _)| sorted(a)).collect();
        assert_eq!(distinct.len(), 126);
    }

    #[test]
    fn a_big_roster_samples_distinct_even_splits_up_to_the_cap() {
        let rng = &mut StdRng::seed_from_u64(1);
        let splits = sampled_splits(&ids(20), &[0, 0], rng);
        assert_eq!(splits.len(), SAMPLED_CANDIDATES);
        assert!(splits.iter().all(|(a, b)| a.len() == 10 && b.len() == 10));
        let mut seen = HashSet::new();
        for (a, b) in &splits {
            assert!(!seen.contains(&sorted(b)), "a mirror was sampled");
            assert!(seen.insert(sorted(a)), "a split was sampled twice");
        }
        // 4 players have only 3 splits: the sampling gives up after its attempts.
        let few = sampled_splits(&ids(4), &[0, 0], rng);
        assert_eq!(few.len(), 3);
    }

    #[test]
    fn the_pool_keeps_close_candidates_within_its_bounds() {
        let split = (vec![], vec![]);
        let mut few: Vec<(f64, Split)> = [0.5, 0.0, 0.9, 0.1]
            .into_iter()
            .map(|c| (c, split.clone()))
            .collect();
        let costs: Vec<f64> = selection_pool(&mut few).iter().map(|c| c.0).collect();
        assert_eq!(costs, [0.0, 0.1, 0.5, 0.9]);
        let mut many: Vec<(f64, Split)> = (0..200)
            .map(|i| (f64::from(i) / 1000.0, split.clone()))
            .collect();
        assert_eq!(selection_pool(&mut many).len(), MAX_SELECTION_POOL);
    }

    #[test]
    fn without_history_every_player_scores_the_same() {
        let scores = player_scores(
            &ids(4),
            &[],
            &[],
            &LegacyStats::default(),
            NaiveDateTime::MIN,
            &Skills::new(),
        );
        assert!(scores.values().all(|s| *s == 0.5));
    }

    #[test]
    fn the_season_counts_more_with_every_match_played_in_it() {
        assert_eq!(season_weight(0), 0.0);
        assert_eq!(season_weight(8), 0.5);
        assert!(season_weight(3) < season_weight(12));
    }

    #[test]
    fn a_skill_level_counts_as_much_as_the_stats() {
        let roster = ids(2);
        let skills: Skills = [(roster[0], 5)].into();
        let scores = player_scores(
            &roster,
            &[],
            &[],
            &LegacyStats::default(),
            NaiveDateTime::MIN,
            &skills,
        );
        assert_eq!(scores[&roster[0]], 1.0);
        assert_eq!(scores[&roster[1]], 0.5);
    }

    #[test]
    fn normalized_values_span_zero_to_one() {
        assert_eq!(normalize(&[2.0, 4.0, 3.0]), [0.0, 1.0, 0.5]);
        assert_eq!(normalize(&[1.0, 1.0]), [0.5, 0.5]);
    }

    #[test]
    fn outfield_positions_split_evenly_cost_nothing() {
        let [d1, d2, m1, m2] = [1, 2, 3, 4].map(Uuid::from_u128);
        let positions: Positions = [
            (d1, Some(Position::Defensa)),
            (d2, Some(Position::Defensa)),
            (m1, Some(Position::Centrocampista)),
            (m2, Some(Position::Centrocampista)),
        ]
        .into();
        assert_eq!(position_imbalance(&[d1, m1], &[d2, m2], &positions), 0.0);
        assert_eq!(position_imbalance(&[d1, d2], &[m1, m2], &positions), 1.0);
    }

    #[test]
    fn each_goalkeeper_goes_to_a_team_of_their_own() {
        let roster = ids(10);
        let players: Vec<Player> = roster
            .iter()
            .enumerate()
            .map(|(i, id)| Player {
                id: *id,
                name: format!("P{i}"),
                group: Group::Regular,
                position: (i % 5 == 0).then_some(Position::Portero),
                skill: None,
            })
            .collect();
        let history = History {
            meetups: &[],
            players: &players,
            legacy: &LegacyStats::default(),
            today: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        };
        for seed in 0..20 {
            let teams = assign(&roster, 2, &history, &mut StdRng::seed_from_u64(seed)).unwrap();
            let keepers: HashSet<Option<Uuid>> = teams.iter().map(|t| t.goalkeeper).collect();
            let expected = [Some(roster[0]), Some(roster[5])].into();
            assert_eq!(keepers, expected);
            assert!(
                teams
                    .iter()
                    .all(|t| t.players.len() == 5 && t.players[0] == t.goalkeeper.unwrap())
            );
        }
    }

    #[test]
    fn the_two_strongest_players_end_up_apart() {
        let roster = ids(10);
        let score = [0.77, 0.67, 0.66, 0.57, 0.52, 0.23, 0.21, 0.19, 0.18, 0.12];
        let scores: Scores = roster.iter().copied().zip(score).collect();
        for seed in 0..200 {
            let rng = &mut StdRng::seed_from_u64(seed);
            let (a, _) = optimize(
                &roster,
                &scores,
                &PairCounts::new(),
                &Positions::new(),
                (&[0, 0], &[0.0, 0.0]),
                rng,
            )
            .unwrap();
            assert_ne!(a.contains(&roster[0]), a.contains(&roster[1]));
        }
    }

    #[test]
    fn a_goalkeepers_strength_evens_the_teams() {
        let roster = ids(4);
        let scores: Scores = roster.iter().copied().zip([0.5, 0.4, 0.3, 0.2]).collect();
        let stars = HashSet::new();
        let split = (vec![roster[0], roster[3]], vec![roster[1], roster[2]]);
        let cost = |held: [f64; 2]| {
            cost(
                &split,
                &scores,
                &PairCounts::new(),
                0,
                &Positions::new(),
                &stars,
                &held,
            )
        };
        assert!((cost([0.0, 0.0]) - 0.0).abs() < 1e-9);
        assert!((cost([0.3, 0.0]) - 0.3).abs() < 1e-9);
    }
}
