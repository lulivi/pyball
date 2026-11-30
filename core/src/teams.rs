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
//! Teams and rounds: a meetup's teams, how the algorithms make them, and the ruleset of a
//! triangular that picks who plays the next round.

use std::collections::HashMap;

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};
use uuid::Uuid;

use crate::balanced;
use crate::data::{LegacyStats, Match, MatchResult, Meetup, Player, Position, Team};

/// The names of a meetup's teams, in order.
pub const TEAM_NAMES: [&str; 3] = ["A", "B", "C"];

/// How many rounds in a row a winner may play before it must rest.
const MAX_CONSECUTIVE: usize = 3;

/// The month a season starts in, on its first day.
const SEASON_START_MONTH: u32 = 9;

/// How an algorithm makes teams.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Algorithm {
    /// Balanced by each player's history, `balanceado`.
    Balanced,
    /// Shuffled, ignoring history, `random`.
    Random,
}

/// New teams refused: a result is recorded and they are not as many as the teams that
/// played it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TeamCountLocked;

/// What the algorithms read besides the players: the meetups played, the club's players
/// for their positions, and the assists tracked before PyBall.
pub struct History<'a> {
    pub meetups: &'a [Meetup],
    pub players: &'a [Player],
    pub legacy: &'a LegacyStats,
    pub today: NaiveDate,
}

/// One team an algorithm made: its players, its goalkeeper among them if it has one.
#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    pub players: Vec<Uuid>,
    pub goalkeeper: Option<Uuid>,
}

/// The finished meetups, those of the season `today` is in, and the day that season
/// started: the 1st of September.
pub struct SeasonScope<'a> {
    pub finished: Vec<&'a Meetup>,
    pub season: Vec<&'a Meetup>,
    pub start: NaiveDateTime,
}

impl Algorithm {
    /// The algorithm called `name`, or the refusal `/manage` shows.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "balanceado" => Ok(Self::Balanced),
            "random" => Ok(Self::Random),
            _ => Err(format!(
                "Unknown algorithm '{name}'. Available: balanceado, random"
            )),
        }
    }
}

impl Meetup {
    /// Set two or three teams, closing signup and with it any substitute search. Before
    /// any result, new teams drop the round pending between the previous ones; after one,
    /// the rounds are kept, so the number of teams cannot change.
    pub fn set_teams(&mut self, teams: Vec<Team>) -> Result<(), TeamCountLocked> {
        if !self.has_recorded_results() {
            self.matches.clear();
        } else if self
            .teams
            .as_ref()
            .is_none_or(|old| old.len() != teams.len())
        {
            return Err(TeamCountLocked);
        }
        self.teams = Some(teams);
        self.substitute_search = false;
        Ok(())
    }

    /// The round being played: the last match, while it has no result.
    pub fn current_match(&self) -> Option<&Match> {
        self.matches.last().filter(|m| m.result.is_none())
    }

    /// Make teams of its roster with `algorithm` and open their first round, without
    /// saving; the refusal `/manage` shows if it cannot.
    pub fn build_teams<R: Rng + ?Sized>(
        &mut self,
        algorithm: Algorithm,
        count: usize,
        history: &History,
        rng: &mut R,
    ) -> Result<(), String> {
        if !(2..=3).contains(&count) {
            return Err("team_count must be 2 or 3".to_owned());
        }
        if self.players.len() < count {
            return Err(format!("Need at least {count} players to create teams."));
        }
        let assignments = match algorithm {
            Algorithm::Random => random_teams(&self.players, count, rng),
            Algorithm::Balanced => balanced::assign(&self.players, count, history, rng)?,
        };
        let teams = assignments
            .into_iter()
            .zip(TEAM_NAMES)
            .map(|(a, name)| Team {
                name: name.to_owned(),
                players: a.players,
                goalkeeper: a.goalkeeper,
            })
            .collect();
        self.set_teams(teams)
            .map_err(|_| "Meetup has a recorded result".to_owned())?;
        self.open_first_round(rng);
        Ok(())
    }

    /// Open the first round of its teams, unless it has played or is playing one: A
    /// against B, or two of three teams at random.
    pub fn open_first_round<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let Some(teams) = &self.teams else { return };
        if !self.matches.is_empty() {
            return;
        }
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        let pairing = first_pairing(&names, rng);
        self.matches.push(Match {
            teams_playing: pairing,
            result: None,
        });
    }

    /// The round after the last one of a triangular, which has a result: the team that
    /// rested enters against the winner, unless the winner played [`MAX_CONSECUTIVE`]
    /// rounds in a row, then the loser. After a draw the team with the shorter run stays
    /// on, a coin deciding a tie.
    pub fn next_round<R: Rng + ?Sized>(&self, rng: &mut R) -> [String; 2] {
        let last = self.matches.last().expect("a played round");
        let result = last.result.as_ref().expect("a played round");
        let [x, y] = &last.teams_playing;
        let teams = self.teams.as_deref().unwrap_or_default();
        let entering = teams
            .iter()
            .map(|t| &t.name)
            .find(|name| *name != x && *name != y)
            .expect("a third team")
            .clone();
        let streak = |team: &String| {
            self.matches
                .iter()
                .rev()
                .take_while(|m| m.teams_playing.contains(team))
                .count()
        };
        let (run_x, run_y) = (streak(x), streak(y));
        let stays = match winner_index(result) {
            None if run_x == run_y => [x, y].choose(rng).copied().unwrap(),
            None if run_x < run_y => x,
            None => y,
            Some(winner) => {
                let (winner, loser, run) = if winner == 0 {
                    (x, y, run_x)
                } else {
                    (y, x, run_y)
                };
                if run >= MAX_CONSECUTIVE {
                    loser
                } else {
                    winner
                }
            }
        };
        [stays.clone(), entering]
    }
}

/// The index in its match of the team that won, or `None` for a draw.
pub fn winner_index(result: &MatchResult) -> Option<usize> {
    match result.score_a.cmp(&result.score_b) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

/// The players of team `name` of `meetup`; none if it has no such team.
pub fn team_players<'a>(meetup: &'a Meetup, name: &str) -> &'a [Uuid] {
    meetup
        .teams
        .iter()
        .flatten()
        .find(|t| t.name == name)
        .map_or(&[], |t| &t.players)
}

/// Split `meetups` by the season `today` is in.
pub fn season_scope(meetups: &[Meetup], today: NaiveDate) -> SeasonScope<'_> {
    let year = if today.month() >= SEASON_START_MONTH {
        today.year()
    } else {
        today.year() - 1
    };
    let start = NaiveDate::from_ymd_opt(year, SEASON_START_MONTH, 1).unwrap();
    let finished: Vec<&Meetup> = meetups
        .iter()
        .filter(|m| m.matches.last().is_some_and(|last| last.result.is_some()))
        .collect();
    let season = finished
        .iter()
        .copied()
        .filter(|m| m.date.0.date() >= start)
        .collect();
    SeasonScope {
        finished,
        season,
        start: start.and_hms_opt(0, 0, 0).unwrap(),
    }
}

/// The position of each of `ids` among `players`, if they have one.
pub fn positions(ids: &[Uuid], players: &[Player]) -> HashMap<Uuid, Option<Position>> {
    let known: HashMap<Uuid, Option<Position>> =
        players.iter().map(|p| (p.id, p.position)).collect();
    ids.iter()
        .map(|id| (*id, known.get(id).copied().flatten()))
        .collect()
}

/// `players` shuffled and dealt to `count` teams in turn.
fn random_teams<R: Rng + ?Sized>(players: &[Uuid], count: usize, rng: &mut R) -> Vec<Assignment> {
    let mut shuffled = players.to_vec();
    shuffled.shuffle(rng);
    (0..count)
        .map(|i| Assignment {
            players: shuffled.iter().skip(i).step_by(count).copied().collect(),
            goalkeeper: None,
        })
        .collect()
}

/// The two teams of `names` that play first: both of two, or two of three with one
/// resting at random, in their order.
fn first_pairing<R: Rng + ?Sized>(names: &[&str], rng: &mut R) -> [String; 2] {
    let resting = if names.len() == 3 {
        names.choose(rng).copied()
    } else {
        None
    };
    let playing: Vec<String> = names
        .iter()
        .filter(|n| Some(**n) != resting)
        .map(|n| (*n).to_owned())
        .collect();
    [playing[0].clone(), playing[1].clone()]
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;

    fn team(name: &str, players: &[u128]) -> Team {
        let players = players.iter().copied().map(Uuid::from_u128).collect();
        Team {
            name: name.into(),
            players,
            goalkeeper: None,
        }
    }

    fn round(a: &str, b: &str, score: Option<(u32, u32)>) -> Match {
        Match {
            teams_playing: [a.into(), b.into()],
            result: score.map(|(score_a, score_b)| MatchResult {
                score_a,
                score_b,
                events: vec![],
            }),
        }
    }

    fn triangular(rounds: Vec<Match>) -> Meetup {
        let date = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let mut meetup = Meetup::new(date.and_hms_opt(20, 0, 0).unwrap(), "Campo".into(), 9);
        meetup.teams = Some(vec![team("A", &[1]), team("B", &[2]), team("C", &[3])]);
        meetup.matches = rounds;
        meetup
    }

    #[test]
    fn the_winner_stays_on_against_the_team_that_rested() {
        let meetup = triangular(vec![round("A", "B", Some((0, 2)))]);
        let next = meetup.next_round(&mut StdRng::seed_from_u64(1));
        assert_eq!(next, ["B".to_owned(), "C".to_owned()]);
    }

    #[test]
    fn a_winner_of_three_rounds_in_a_row_rests() {
        let meetup = triangular(vec![
            round("A", "B", Some((1, 0))),
            round("A", "C", Some((1, 0))),
            round("A", "B", Some((1, 0))),
        ]);
        let next = meetup.next_round(&mut StdRng::seed_from_u64(1));
        assert_eq!(next, ["B".to_owned(), "C".to_owned()]);
    }

    #[test]
    fn after_a_draw_the_team_with_the_shorter_run_stays_on() {
        let meetup = triangular(vec![
            round("A", "B", Some((1, 0))),
            round("A", "C", Some((1, 1))),
        ]);
        let next = meetup.next_round(&mut StdRng::seed_from_u64(1));
        assert_eq!(next, ["C".to_owned(), "B".to_owned()]);
    }

    #[test]
    fn new_teams_start_afresh_until_a_result_then_keep_their_number() {
        let mut meetup = triangular(vec![round("A", "C", None)]);
        let two = vec![team("A", &[1, 3]), team("B", &[2])];
        meetup.set_teams(two.clone()).unwrap();
        assert!(meetup.matches.is_empty());
        meetup.matches = vec![round("A", "B", Some((1, 0))), round("A", "B", None)];
        let swapped = vec![team("A", &[2, 3]), team("B", &[1])];
        meetup.set_teams(swapped.clone()).unwrap();
        assert_eq!(
            (meetup.teams.as_ref(), meetup.matches.len()),
            (Some(&swapped), 2)
        );
        let three = vec![team("A", &[1]), team("B", &[2]), team("C", &[3])];
        assert_eq!(meetup.set_teams(three), Err(TeamCountLocked));
    }

    #[test]
    fn the_first_round_of_three_teams_rests_one_of_them() {
        let mut meetup = triangular(vec![]);
        meetup.open_first_round(&mut StdRng::seed_from_u64(7));
        let [a, b] = &meetup.matches[0].teams_playing;
        assert!(a < b && a != b, "{a} {b}");
    }

    #[test]
    fn a_season_starts_on_the_first_of_september() {
        let start = |y, m, d| {
            let today = NaiveDate::from_ymd_opt(y, m, d).unwrap();
            season_scope(&[], today).start.date()
        };
        assert_eq!(
            start(2026, 8, 31),
            NaiveDate::from_ymd_opt(2025, 9, 1).unwrap()
        );
        assert_eq!(
            start(2026, 9, 1),
            NaiveDate::from_ymd_opt(2026, 9, 1).unwrap()
        );
    }

    #[test]
    fn random_teams_deal_every_player_in_turn() {
        let players: Vec<Uuid> = (1..=7).map(Uuid::from_u128).collect();
        let teams = random_teams(&players, 3, &mut StdRng::seed_from_u64(3));
        let sizes: Vec<usize> = teams.iter().map(|t| t.players.len()).collect();
        assert_eq!(sizes, [3, 2, 2]);
        let mut dealt: Vec<Uuid> = teams.into_iter().flat_map(|t| t.players).collect();
        dealt.sort();
        assert_eq!(dealt, players);
    }
}
