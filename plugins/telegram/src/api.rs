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

//! The plugin's calls to PyBall's plugin API (`/api/v1`) and the shapes it reads back.

use pyball_client::endpoints;
use serde::Deserialize;

endpoints! {
    SETTINGS: GET "/settings" -> Settings;
    PLAYERS: GET "/players" -> Vec<Player>;
    ACTIVE: GET "/meetups/active" -> Meetup;
    MEETUPS: GET "/meetups" -> Vec<Meetup>;
    SUMMARY: GET "/meetups/{meetup_id}/summary" -> Summary;
    STATS: GET "/stats.png" -> Vec<u8>;
    JOIN: PUT "/meetups/{meetup_id}/players/{player_id}" -> Meetup;
    LEAVE: DELETE "/meetups/{meetup_id}/players/{player_id}" -> Meetup;
    EVENTS: GET "/events" -> Event;
}

/// The club settings messages are displayed with.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Settings {
    /// How dates are written, as a `strftime` format.
    pub display_date_format: String,
    /// The club's `locale`, such as `es_ES.UTF-8`.
    pub locale: String,
}

/// A player.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Player {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub name: String,
    /// `regular` or `substitute`.
    pub group: String,
}

/// One team of a meetup, in the club color of its position.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Team {
    /// Its positional name, `A`, `B` or `C`, which [`Match::teams`] refers to.
    pub name: String,
    /// The club color it wears.
    pub color: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub emoji: String,
    /// Player ids.
    pub players: Vec<String>,
}

/// One match: the names of the two teams playing and its score, `None` while played.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Match {
    #[allow(clippy::missing_docs_in_private_items)]
    pub teams: Vec<String>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub score: Option<Vec<u32>>,
}

/// A meetup, its roster as player ids.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Meetup {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: String,
    /// `YYYY-MM-DDTHH:MM:SS`, PyBall's local time.
    pub date: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub location: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub capacity: usize,
    #[allow(clippy::missing_docs_in_private_items)]
    pub substitute_search: bool,
    /// Player ids.
    pub players: Vec<String>,
    /// `None` until its teams are made.
    pub teams: Option<Vec<Team>>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub matches: Vec<Match>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub closed: bool,
}

impl Meetup {
    /// Whether players may still join or leave: there are no teams yet.
    pub fn signup_open(&self) -> bool {
        self.teams.is_none()
    }
}

/// The result summary of a closed meetup.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Summary {
    #[allow(clippy::missing_docs_in_private_items)]
    pub text: String,
}

/// Something that happened to a meetup, with the meetup right after.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Event {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: u64,
    #[allow(clippy::missing_docs_in_private_items)]
    #[serde(rename = "type")]
    pub kind: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub meetup: Meetup,
    /// Only on `meetup.date_changed`: the date it moved from, like [`Meetup::date`].
    pub previous_date: Option<String>,
}
