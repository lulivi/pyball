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

//! activity's one call to PyBall's plugin API, the event stream, and what it reads.

use pyball_client::endpoints;
use serde::Deserialize;

endpoints! {
    EVENTS: GET "/events" -> Event;
    SETTINGS: GET "/settings" -> Settings;
}

/// The club settings messages are written with.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Settings {
    /// The club's `locale`, such as `es_ES.UTF-8`.
    pub locale: String,
}

/// One server-sent event, with only the fields the activity feed shows.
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
    /// Only on `player.joined` and `player.left`.
    pub player: Option<Player>,
    /// Only on `player.joined` and `player.left`.
    pub is_substitute: Option<bool>,
    /// Only on `meetup.date_changed`: the date it moved from, like [`Meetup::date`].
    pub previous_date: Option<String>,
}

/// The meetup an event is about.
#[derive(Debug, Clone, Default, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Meetup {
    /// `YYYY-MM-DDTHH:MM:SS`, PyBall's local time.
    pub date: String,
    #[allow(clippy::missing_docs_in_private_items)]
    pub location: String,
    /// `None` until its teams are made.
    pub teams: Option<Vec<Team>>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub matches: Vec<Match>,
}

/// One team of the meetup.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Team {
    /// Its positional name, `A`, `B` or `C`, which [`Match::teams`] refers to.
    pub name: String,
    /// The club color it wears, the name players know it by.
    pub color: String,
}

/// One match of the meetup.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Match {
    /// The names of the two teams playing.
    pub teams: Vec<String>,
    /// Goals of each team in [`Match::teams`] order, `None` while it is played.
    pub score: Option<Vec<u32>>,
}

/// The player who joined or left.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Player {
    #[allow(clippy::missing_docs_in_private_items)]
    pub name: String,
}
