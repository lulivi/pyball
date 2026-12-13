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

//! The stats of the season or of all time, as JSON on `/api/v1/stats` and as an image on
//! `/api/v1/stats.png` and `/api/matches/{date}/stats.png`.
//!
//! The season is the one of today unless `until` names a meetup, so only stats as of a
//! meetup are pinned by season.

use pyball_contract::{CLOSED_MEETUP, Core, assert_error, open_meetup, player};
use serde_json::{Value, json};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const WIDTH: u32 = 1170;
const CLOSED_DATE: &str = "2026-11-25T20:00";
/// Last season's meetup that [`club`] adds, won 1-0 by A.
const LAST_SEASON: &str = "10000000-0000-4000-8000-000000000003";
/// The meetup after the fixture's that [`club`] adds, won 0-3 by B.
const LATER: &str = "10000000-0000-4000-8000-000000000004";
/// The open meetup that [`add_unfinished`] adds.
const OPEN: &str = "10000000-0000-4000-8000-000000000002";
/// The meetup closed with no result that [`add_unfinished`] adds.
const NO_RESULT: &str = "10000000-0000-4000-8000-000000000005";

#[test]
fn the_stats_as_of_a_meetup_count_its_season_up_to_it() {
    let core = club();
    let reply = core.call("GET", "/stats?until={id}", &[LATER], None);
    assert_eq!(reply.status, 200, "{reply:?}");
    // Last season's meetup is left out; Kike keeps only this season's legacy assist. On
    // equal points and matches, names sort by code point, so Álvaro drops from 5th to 10th.
    let ab = [(1, 2), (1, 3), (1, 4), (1, 5), (2, 3)];
    assert_eq!(
        reply.json,
        json!({
            "scope": "season", "latest_match_date": "2026-12-09T20:00:00",
            "players": [
                line(2, [2, 1, 0, 1, 3, 0, 0, 1], [Some(0), None, None]),
                line(3, [2, 1, 0, 1, 3, 0, 0, 0], [Some(0), None, None]),
                line(4, [2, 1, 0, 1, 3, 1, 0, 0], [Some(0), Some(-1), None]),
                line(5, [2, 1, 0, 1, 3, 1, 1, 0], [Some(0), Some(-1), Some(-1)]),
                line(6, [2, 1, 0, 1, 3, 2, 0, 0], [None, None, None]),
                line(7, [2, 1, 0, 1, 3, 0, 2, 0], [None, None, None]),
                line(8, [2, 1, 0, 1, 3, 1, 0, 0], [None, Some(-1), None]),
                line(9, [2, 1, 0, 1, 3, 0, 0, 0], [None, None, None]),
                line(10, [2, 1, 0, 1, 3, 0, 0, 0], [None, None, None]),
                line(1, [2, 1, 0, 1, 3, 0, 0, 0], [Some(-5), None, None]),
                line(11, [0, 0, 0, 0, 0, 0, 1, 0], [None, None, Some(-1)]),
            ],
            "chemistry": [chemistry(6, 7, 2), chemistry(4, 5, 1)],
            "winning_pairs": ab.map(|(a, b)| winning_pair(a, b, 1)),
        })
    );
}

#[test]
fn the_all_time_stats_as_of_a_meetup_count_every_meetup_up_to_it() {
    let core = club();
    let reply = core.call(
        "GET",
        "/stats?scope=alltime&until={id}",
        &[CLOSED_MEETUP],
        None,
    );
    assert_eq!(reply.status, 200, "{reply:?}");
    // The later meetup is left out; Kike has every legacy assist. Rank changes are against
    // last season's meetup alone, where Álvaro was the only scorer.
    let ab = [(1, 2), (1, 3), (1, 4), (1, 5), (2, 3)];
    assert_eq!(
        reply.json,
        json!({
            "scope": "alltime", "latest_match_date": "2026-11-25T20:00:00",
            "players": [
                line(2, [2, 2, 0, 0, 6, 0, 1, 0], [Some(0), None, Some(0)]),
                line(3, [2, 2, 0, 0, 6, 0, 0, 0], [Some(0), None, None]),
                line(4, [2, 2, 0, 0, 6, 1, 0, 0], [Some(0), None, None]),
                line(5, [2, 2, 0, 0, 6, 1, 1, 0], [Some(0), None, None]),
                line(1, [2, 2, 0, 0, 6, 1, 0, 0], [Some(0), Some(-3), None]),
                line(11, [0, 0, 0, 0, 0, 0, 3, 0], [None, None, Some(0)]),
                line(6, [2, 0, 0, 2, 0, 0, 0, 0], [None, None, None]),
                line(7, [2, 0, 0, 2, 0, 0, 0, 0], [None, None, None]),
                line(8, [2, 0, 0, 2, 0, 1, 0, 0], [None, None, None]),
                line(9, [2, 0, 0, 2, 0, 0, 0, 0], [None, None, None]),
                line(10, [2, 0, 0, 2, 0, 0, 0, 0], [None, None, None]),
            ],
            "chemistry": [chemistry(1, 2, 1), chemistry(4, 5, 1)],
            "winning_pairs": ab.map(|(a, b)| winning_pair(a, b, 2)),
        })
    );
}

#[test]
fn the_stats_are_as_of_the_latest_meetup_by_default() {
    let core = club();
    let latest = core.call("GET", "/stats?scope=alltime", &[], None);
    let until = core.call("GET", "/stats?scope=alltime&until={id}", &[LATER], None);
    assert_eq!(latest.status, 200, "{latest:?}");
    assert_eq!(latest.json, until.json);
}

#[test]
fn the_stats_are_only_as_of_a_finished_meetup() {
    let core = club();
    add_unfinished(&core);
    for (until, status, code) in [
        (
            "10000000-0000-4000-8000-000000000099",
            404,
            "meetup_not_found",
        ),
        ("not-an-id", 404, "meetup_not_found"),
        (OPEN, 409, "meetup_not_closed"),
        (NO_RESULT, 409, "meetup_has_no_result"),
    ] {
        let reply = core.call("GET", "/stats?until={id}", &[until], None);
        assert_error(&reply, status, code, json!({}));
    }
}

#[test]
fn an_unknown_scope_is_rejected() {
    let core = Core::start();
    for path in ["/stats?scope=forever", "/stats.png?scope=forever"] {
        assert_eq!(core.call("GET", path, &[], None).status, 422, "{path}");
    }
}

#[test]
fn the_stats_need_a_token() {
    let core = Core::start();
    core.assert_unauthorized("GET", "/stats", None);
    core.assert_unauthorized("GET", "/stats.png", None);
}

#[test]
fn the_stats_image_is_a_png_for_each_scope() {
    let core = club();
    for query in ["", "?scope=season", "?scope=alltime"] {
        let response = core
            .request("GET", &format!("/stats.png{query}"), Some(core.token()))
            .send()
            .unwrap();
        assert_eq!(response.status(), 200, "{query}");
        assert_eq!(response.headers()["content-type"], "image/png", "{query}");
        let (width, _) = png_size(&response.bytes().unwrap());
        assert_eq!(width, WIDTH, "{query}");
    }
}

#[test]
fn the_stats_image_grows_with_the_stats() {
    let empty = Core::start();
    std::fs::remove_file(empty.data_path("meetups/20261125T2000.json")).unwrap();
    let full = club();
    let height = |core: &Core| {
        let response = core
            .request("GET", "/stats.png?scope=alltime", Some(core.token()))
            .send()
            .unwrap();
        png_size(&response.bytes().unwrap()).1
    };
    assert!(height(&full) > height(&empty));
}

#[test]
fn a_finished_match_downloads_its_stats_image() {
    let core = club();
    let response = core
        .page_request("GET", &format!("/api/matches/{CLOSED_DATE}/stats.png"))
        .header(
            reqwest::header::COOKIE,
            format!("pyball_manage_token={}", core.token()),
        )
        .send()
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "image/png");
    assert_eq!(
        response.headers()["content-disposition"],
        format!("attachment; filename=\"stats-{CLOSED_DATE}.png\"")
    );
    assert_eq!(png_size(&response.bytes().unwrap()).0, WIDTH);
}

#[test]
fn only_a_match_finished_with_a_result_has_a_stats_image() {
    let core = club();
    add_unfinished(&core);
    for (date, status, code) in [
        ("not-a-date", 422, "date_invalid"),
        ("2026-12-23T20:00", 404, "meetup_not_found"),
        ("2026-12-02T20:00", 409, "meetup_not_closed"),
        ("2026-12-16T20:00", 409, "meetup_has_no_result"),
    ] {
        let reply = core.page("GET", &format!("/api/matches/{date}/stats.png"), None);
        assert_error(&reply, status, code, json!({}));
    }
}

#[test]
fn the_page_stats_list_the_seasons_and_default_to_the_newest() {
    let core = club();
    let latest = core.call("GET", "/stats?scope=alltime", &[], None);
    let reply = core.page("GET", "/api/stats", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(reply.json["seasons"], json!([2026, 2025]));
    assert_eq!(reply.json["season"], 2026);
    assert_eq!(reply.json["all_time"], latest.json);
    let as_of_later = core.call("GET", "/stats?until={id}", &[LATER], None);
    assert_eq!(reply.json["season_stats"], as_of_later.json);
}

#[test]
fn a_past_season_has_its_stats_as_of_its_last_meetup() {
    let core = club();
    let reply = core.page("GET", "/api/stats?season=2025", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(reply.json["season"], 2025);
    let as_of = core.call("GET", "/stats?until={id}", &[LAST_SEASON], None);
    assert_eq!(reply.json["season_stats"], as_of.json);
}

#[test]
fn a_season_with_no_finished_meetup_has_no_page_stats() {
    let core = club();
    for season in ["2024", "x"] {
        let reply = core.page("GET", &format!("/api/stats?season={season}"), None);
        assert_error(&reply, 404, "not_found", json!({}));
    }
}

#[test]
fn the_match_stats_image_needs_a_token() {
    let core = Core::start();
    let path = format!("/api/matches/{CLOSED_DATE}/stats.png");
    let response = core.page_request("GET", &path).send().unwrap();
    assert_eq!(response.status(), 401);
}

/// A core on the fixture club plus a meetup of last season, won 1-0 by A with Álvaro
/// scoring from Bruno; a later meetup, won 0-3 by B with two goals of Fran from Gonzalo and
/// an own goal of Bruno; and legacy assists of Kike, two last season and one this season.
fn club() -> Core {
    let core = Core::start();
    core.write_data(
        "meetups/20260520T2000.json",
        &finished(
            LAST_SEASON,
            "2026-05-20T20:00:00",
            (1, 0),
            json!([goal(1, Some(2), "A", false)]),
        ),
    );
    core.write_data(
        "meetups/20261209T2000.json",
        &finished(
            LATER,
            "2026-12-09T20:00:00",
            (0, 3),
            json!([
                goal(6, Some(7), "B", false),
                goal(6, Some(7), "B", false),
                goal(2, None, "B", true),
            ]),
        ),
    );
    core.write_data(
        "legacy_stats.json",
        &json!({ "players": { player(11): { "assists_by_match": [
            { "date": "2026-03-01T20:00:00", "count": 2 },
            { "date": "2026-10-01T20:00:00", "count": 1 },
        ] } } }),
    );
    core
}

/// Add an open meetup on 2 December 2026 and one closed with no result on 16 December.
fn add_unfinished(core: &Core) {
    core.write_data("meetups/20261202T2000.json", &open_meetup(2, false));
    let mut no_result = open_meetup(2, false);
    no_result["closed"] = json!(true);
    no_result["id"] = json!(NO_RESULT);
    no_result["date"] = json!("2026-12-16T20:00:00");
    core.write_data("meetups/20261216T2000.json", &no_result);
}

/// A closed meetup of players 1 to 5 as A against 6 to 10 as B, with one match.
fn finished(id: &str, date: &str, score: (u32, u32), events: Value) -> Value {
    let team = |name: &str, first: u32| {
        let players: Vec<String> = (first..first + 5).map(player).collect();
        json!({ "name": name, "players": players, "goalkeeper": null })
    };
    let players: Vec<String> = (1..=10).map(player).collect();
    json!({
        "id": id, "date": date, "location": "Campo", "players": players,
        "teams": [team("A", 1), team("B", 6)],
        "matches": [{ "teams_playing": ["A", "B"], "result": {
            "score_a": score.0, "score_b": score.1, "events": events,
        } }],
        "closed": true, "capacity": 10, "substitute_search": false,
    })
}

fn goal(scorer: u32, assistant: Option<u32>, team: &str, own: bool) -> Value {
    json!({
        "scorer_id": player(scorer), "assistant_id": assistant.map(player), "team": team,
        "timestamp": "20:10:00", "is_own_goal": own,
    })
}

const NAMES: [&str; 11] = [
    "Álvaro", "Bruno", "Carlos", "Dani", "Edu", "Fran", "Gonzalo", "Hugo", "Iván", "Javi", "Kike",
];

/// Fixture player `n`'s line in the standings: matches played, wins, draws, losses, points,
/// goals, assists and own goals, then the rank changes in points, goals and assists.
fn line(n: u32, counts: [u32; 8], deltas: [Option<i32>; 3]) -> Value {
    let [
        played,
        wins,
        draws,
        losses,
        points,
        goals,
        assists,
        own_goals,
    ] = counts;
    json!({
        "player_id": player(n), "name": NAMES[n as usize - 1], "matches_played": played,
        "wins": wins, "draws": draws, "losses": losses, "points": points, "goals": goals,
        "assists": assists, "own_goals": own_goals, "points_rank_delta": deltas[0],
        "goals_rank_delta": deltas[1], "assists_rank_delta": deltas[2],
    })
}

fn chemistry(scorer: u32, assistant: u32, count: u32) -> Value {
    json!({
        "scorer_id": player(scorer), "scorer_name": NAMES[scorer as usize - 1],
        "assistant_id": player(assistant), "assistant_name": NAMES[assistant as usize - 1],
        "count": count,
    })
}

fn winning_pair(a: u32, b: u32, count: u32) -> Value {
    json!({
        "player_a_id": player(a), "player_a_name": NAMES[a as usize - 1],
        "player_b_id": player(b), "player_b_name": NAMES[b as usize - 1], "count": count,
    })
}

/// The width and height of a PNG, which must decode.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.starts_with(PNG_SIGNATURE));
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("a PNG header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a sane size")];
    let info = reader.next_frame(&mut pixels).expect("PNG pixels");
    (info.width, info.height)
}
