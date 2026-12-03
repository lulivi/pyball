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

//! The matches page API `/match` and `/manage` play and review matches with,
//! `/api/matches/*`: the round being played, finishing it, and the summary, events and
//! correction of a finished match. Every write is checked in `data/meetups/` and
//! `data/events.jsonl` too.

use pyball_contract::{Core, assert_error, open_meetup, player};
use serde_json::{Value, json};

const DATE: &str = "2026-12-02T20:00";
const FILE: &str = "meetups/2026-12-02T20:00.json";
const CLOSED_DATE: &str = "2026-11-25T20:00";
const CLOSED_FILE: &str = "meetups/2026-11-25T20:00.json";
const UNKNOWN_DATE: &str = "2026-12-16T20:00";

#[test]
fn the_active_match_is_the_round_being_played() {
    let core = Core::start();
    core.write_data(
        FILE,
        &playing(3, &[("A", "B", Some((1, 0))), ("A", "C", None)]),
    );
    let reply = core.page("GET", "/api/matches/active", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(
        reply.json,
        json!({
            "date": DATE, "teamA": names(&core, [1, 2, 3]), "teamB": names(&core, [7, 8, 9]),
            "nameA": "Blanco", "nameB": "Rojo", "colorA": "#e4e4e7", "colorB": "#b91c1c",
            "colorTextA": "#27272a", "colorTextB": "#fff1f2",
        })
    );
}

#[test]
fn there_is_no_active_match_without_a_round_to_play() {
    let core = Core::start();
    let none = core.page("GET", "/api/matches/active", None);
    assert_error(&none, 404, "no_active_match", json!({}));
    let body = json!({ "date": DATE, "player_ids": [player(1), player(2)] });
    core.page("POST", "/api/meetups", Some(body));
    let without_teams = core.page("GET", "/api/matches/active", None);
    assert_error(&without_teams, 404, "no_active_match", json!({}));
}

#[test]
fn finishing_a_classic_match_records_its_goals_and_closes_the_meetup() {
    let core = Core::start();
    core.write_data(FILE, &playing(2, &[("A", "B", None)]));
    let goals = json!([
        { "scorer": "bruno", "assistant": "Carlos", "team": "A", "timestamp": "20:05" },
        { "scorer": "Fran", "assistant": null, "team": "B", "timestamp": "20:31:15" },
        { "scorer": "Edu", "assistant": null, "team": "A", "timestamp": "20:50",
          "is_own_goal": true },
    ]);
    let body = json!({ "events": goals, "finalScore": { "A": 2, "B": 1 } });
    let reply = core.page("POST", &result(DATE), Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(
        reply.json,
        json!({ "meetup_date": DATE, "score_a": 2, "score_b": 1 })
    );
    let saved = core.data(FILE);
    assert_eq!(saved["closed"], true);
    let goal = |scorer: u32, assistant: Option<u32>, team: &str, at: &str, own: bool| {
        json!({
            "scorer_id": player(scorer), "assistant_id": assistant.map(player), "team": team,
            "timestamp": at, "is_own_goal": own,
        })
    };
    assert_eq!(
        saved["matches"],
        json!([{
            "teams_playing": ["A", "B"],
            "result": { "score_a": 2, "score_b": 1, "events": [
                goal(2, Some(3), "A", "20:05:00", false),
                goal(6, None, "B", "20:31:15", false),
                goal(5, None, "A", "20:50:00", true),
            ]},
        }])
    );
    assert_recorded(&core, "match.closed", DATE);
}

#[test]
fn finishing_a_triangular_round_opens_the_next_one() {
    // The winner stays on against the team that rested, unless it has played three
    // rounds in a row: then the loser stays on.
    let cases = [
        (
            vec![("A", "B", None)],
            (1, 0),
            ("A", "C"),
            [1, 2, 3],
            [7, 8, 9],
        ),
        (
            vec![
                ("A", "B", Some((1, 0))),
                ("A", "C", Some((2, 0))),
                ("A", "B", None),
            ],
            (1, 0),
            ("B", "C"),
            [4, 5, 6],
            [7, 8, 9],
        ),
    ];
    for (rounds, (a, b), next, team_a, team_b) in cases {
        let core = Core::start();
        core.write_data(FILE, &playing(3, &rounds));
        let body = json!({ "events": [], "finalScore": { "A": a, "B": b } });
        let reply = core.page("POST", &result(DATE), Some(body));
        assert_eq!(reply.status, 200, "{reply:?}");
        let color = |team: &str| match team {
            "A" => ("Blanco", "#e4e4e7", "#27272a"),
            "B" => ("Negro", "#27272a", "#e4e4e7"),
            _ => ("Rojo", "#b91c1c", "#fff1f2"),
        };
        let (first, second) = (color(next.0), color(next.1));
        assert_eq!(
            reply.json,
            json!({
                "meetup_date": DATE, "score_a": a, "score_b": b,
                "next_round": {
                    "teamA": names(&core, team_a), "teamB": names(&core, team_b),
                    "nameA": first.0, "nameB": second.0, "colorA": first.1,
                    "colorB": second.1, "colorTextA": first.2, "colorTextB": second.2,
                },
            })
        );
        let saved = core.data(FILE);
        let mut expected = playing(3, &rounds)["matches"].clone();
        let matches = expected.as_array_mut().unwrap();
        matches.last_mut().unwrap()["result"] = json!({ "score_a": a, "score_b": b, "events": [] });
        matches.push(json!({ "teams_playing": [next.0, next.1], "result": null }));
        assert_eq!(
            (&saved["matches"], &saved["closed"]),
            (&expected, &json!(false))
        );
        assert_eq!(core.event_log(), Vec::<Value>::new());
    }
}

#[test]
fn finishing_a_match_is_refused_when_it_cannot_be_recorded() {
    let core = Core::start();
    core.write_data(FILE, &playing(2, &[("A", "B", None)]));
    let body = |date: &str, goals: Value| {
        (
            date.to_owned(),
            json!({ "events": goals, "finalScore": { "A": 1, "B": 0 } }),
        )
    };
    let goal = |scorer: &str, assistant: Option<&str>, own: bool| {
        json!([{
            "scorer": scorer, "assistant": assistant, "team": "A", "timestamp": "20:05",
            "is_own_goal": own,
        }])
    };
    let refusals = [
        (body("x", json!([])), 422, "date_invalid", json!({})),
        (
            body(UNKNOWN_DATE, json!([])),
            404,
            "meetup_not_found",
            json!({}),
        ),
        (
            body(CLOSED_DATE, json!([])),
            409,
            "meetup_closed",
            json!({}),
        ),
        (
            body(DATE, goal("Zacarías", None, false)),
            422,
            "player_no_match",
            json!({ "query": "zacarías" }),
        ),
        (
            body(DATE, goal(" ", None, false)),
            422,
            "query_empty",
            json!({}),
        ),
        (
            body(DATE, goal("Bruno", Some("Carlos"), true)),
            422,
            "own_goal_with_assistant",
            json!({}),
        ),
    ];
    assert_refusals(&core, &refusals);
    let core = Core::start();
    let roster = json!({ "date": DATE, "player_ids": [player(1), player(2)] });
    core.page("POST", "/api/meetups", Some(roster));
    let refusals = [(body(DATE, json!([])), 422, "no_pending_match", json!({}))];
    assert_refusals(&core, &refusals);
}

#[test]
fn a_finished_classic_match_has_a_summary_to_paste() {
    let core = Core::start();
    let reply = core.page("GET", &format!("/api/matches/{CLOSED_DATE}/summary"), None);
    assert_eq!(reply.status, 200, "{reply:?}");
    let message = "\
🎉 *Convocatoria: 2026-11-25 20:00*
📍 *Campo*

*RESULTADO:*

⚪ *Blanco - 2*
🧤 Álvaro
Bruno
Carlos
Dani ⚽
Edu ⚽🅰️

⚫ *Negro - 1*
Fran
Gonzalo
Hugo ⚽
Iván
Javi

*GOLES:*
  - ⚽ 10' Dani (asist. Edu)
  - ⚽ 25' Hugo
  - ⚽ 40' Edu";
    assert_eq!(
        reply.json,
        json!({ "date_label": "25 November", "message": message })
    );
}

#[test]
fn a_finished_triangular_has_each_team_record_and_every_round_in_its_summary() {
    let core = Core::start();
    let mut meetup = playing(3, &[("A", "B", Some((1, 0))), ("A", "C", Some((0, 0)))]);
    meetup["matches"][0]["result"]["events"] = json!([{
        "scorer_id": player(2), "assistant_id": player(1), "team": "A",
        "timestamp": "20:07:00", "is_own_goal": false,
    }]);
    meetup["matches"][1]["result"]["events"] = json!([{
        "scorer_id": player(8), "assistant_id": null, "team": "A",
        "timestamp": "20:19:00", "is_own_goal": true,
    }]);
    meetup["matches"][1]["result"]["score_a"] = json!(1);
    meetup["closed"] = json!(true);
    core.write_data(FILE, &meetup);
    let reply = core.page("GET", &format!("/api/matches/{DATE}/summary"), None);
    assert_eq!(reply.status, 200, "{reply:?}");
    let message = "\
🎉 *Convocatoria: 2026-12-02 20:00*
📍 *Campo*

*EQUIPOS:*

⚪ *Blanco* (2V 0E 0D)
🧤 Álvaro 🅰️
Bruno ⚽
Carlos

⚫ *Negro* (0V 0E 1D)
Dani
Edu
Fran

🔴 *Rojo* (0V 0E 1D)
Gonzalo
Hugo 🥅
Iván

*RESULTADO:*

⚪ *Blanco - 1*

⚫ *Negro - 0*

  - ⚽ 07' Bruno (asist. Álvaro)

➖➖➖➖➖➖➖➖➖➖

⚪ *Blanco - 1*

🔴 *Rojo - 0*

  - 🥅 19' Hugo (en propia)";
    assert_eq!(
        reply.json,
        json!({ "date_label": "2 December", "message": message })
    );
}

#[test]
fn a_finished_match_lists_its_goals_newest_first() {
    let core = Core::start();
    let reply = core.page("GET", &format!("/api/matches/{CLOSED_DATE}/events"), None);
    assert_eq!(reply.status, 200, "{reply:?}");
    let goal = |scorer: &str, assistant: Option<&str>, team: &str, at: &str| {
        json!({
            "scorer": scorer, "assistant": assistant, "team": team, "timestamp": at,
            "is_own_goal": false,
        })
    };
    assert_eq!(
        reply.json,
        json!({
            "date": CLOSED_DATE, "nameA": "Blanco", "nameB": "Negro",
            "teamA": names(&core, [1, 2, 3, 4, 5]), "teamB": names(&core, [6, 7, 8, 9, 10]),
            "colorA": "#e4e4e7", "colorB": "#27272a",
            "colorTextA": "#27272a", "colorTextB": "#e4e4e7",
            "events": [
                goal("Edu", None, "A", "20:40"),
                goal("Hugo", None, "B", "20:25"),
                goal("Dani", Some("Edu"), "A", "20:10"),
            ],
        })
    );
}

#[test]
fn only_a_match_finished_with_a_result_has_a_summary_and_events() {
    let core = Core::start();
    core.write_data(FILE, &playing(2, &[("A", "B", None)]));
    let mut unplayed = open_meetup(2, false);
    unplayed["date"] = json!("2026-12-09T20:00:00");
    unplayed["id"] = json!("10000000-0000-4000-8000-000000000003");
    unplayed["closed"] = json!(true);
    core.write_data("meetups/2026-12-09T20:00.json", &unplayed);
    for path in ["summary", "events"] {
        let get = |date: &str| core.page("GET", &format!("/api/matches/{date}/{path}"), None);
        assert_error(&get("x"), 422, "date_invalid", json!({}));
        assert_error(&get(UNKNOWN_DATE), 404, "meetup_not_found", json!({}));
        assert_error(&get(DATE), 409, "meetup_not_closed", json!({}));
        assert_error(
            &get("2026-12-09T20:00"),
            409,
            "meetup_has_no_result",
            json!({}),
        );
    }
}

#[test]
fn editing_a_finished_match_replaces_its_result_and_records_it() {
    let core = Core::start();
    let goals = json!([
        { "scorer": "Hugo", "assistant": "iván", "team": "B", "timestamp": "20:12" },
    ]);
    let body = json!({ "events": goals, "finalScore": { "A": 0, "B": 1 } });
    let reply = core.page("PUT", &result(CLOSED_DATE), Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(
        reply.json,
        json!({ "meetup_date": CLOSED_DATE, "score_a": 0, "score_b": 1 })
    );
    let saved = core.data(CLOSED_FILE);
    assert_eq!(
        saved["matches"][0]["result"],
        json!({ "score_a": 0, "score_b": 1, "events": [{
            "scorer_id": player(8), "assistant_id": player(9), "team": "B",
            "timestamp": "20:12:00", "is_own_goal": false,
        }]})
    );
    assert_eq!(saved["closed"], true);
    assert_recorded(&core, "match.edited", CLOSED_DATE);
}

#[test]
fn editing_a_match_is_refused_unless_it_is_finished() {
    let core = Core::start();
    core.write_data(FILE, &playing(2, &[("A", "B", None)]));
    let body = |goals: Value| json!({ "events": goals, "finalScore": { "A": 1, "B": 0 } });
    let unknown = json!([{ "scorer": "Zacarías", "assistant": null, "team": "A",
                           "timestamp": "20:05" }]);
    let (before, log) = (core.data(CLOSED_FILE), core.event_log());
    for (date, goals, status, code, params) in [
        ("x", json!([]), 422, "date_invalid", json!({})),
        (UNKNOWN_DATE, json!([]), 404, "meetup_not_found", json!({})),
        (DATE, json!([]), 409, "meetup_not_closed", json!({})),
        (
            CLOSED_DATE,
            unknown,
            422,
            "player_no_match",
            json!({ "query": "zacarías" }),
        ),
    ] {
        let reply = core.page("PUT", &result(date), Some(body(goals)));
        assert_error(&reply, status, code, params);
    }
    assert_eq!((core.data(CLOSED_FILE), core.event_log()), (before, log));
}

#[test]
fn the_matches_page_api_needs_a_token() {
    let core = Core::start();
    for (method, path) in [
        ("GET", "/api/matches/active".to_owned()),
        ("POST", result(DATE)),
        ("GET", format!("/api/matches/{CLOSED_DATE}/summary")),
        ("GET", format!("/api/matches/{CLOSED_DATE}/events")),
        ("PUT", result(CLOSED_DATE)),
    ] {
        let response = core.page_request(method, &path).send().unwrap();
        assert_eq!(response.status(), 401, "{method} {path}");
    }
}

/// A round: the two teams playing and, once played, its score.
type Round<'a> = (&'a str, &'a str, Option<(u32, u32)>);

/// [`open_meetup`] with `teams` teams, playing `rounds`.
fn playing(teams: usize, rounds: &[Round]) -> Value {
    let mut meetup = open_meetup(teams, false);
    let matches: Vec<Value> = rounds
        .iter()
        .map(|(a, b, score)| {
            let result = score.map(|(score_a, score_b)| {
                json!({ "score_a": score_a, "score_b": score_b, "events": [] })
            });
            json!({ "teams_playing": [a, b], "result": result })
        })
        .collect();
    meetup["matches"] = json!(matches);
    meetup
}

/// The names of fixture players `ns`, in name order.
fn names<const N: usize>(core: &Core, ns: [u32; N]) -> Vec<Value> {
    let players = core.data("players.json")["players"].clone();
    ns.iter()
        .map(|&n| players[n as usize - 1]["name"].clone())
        .collect()
}

/// The last event is one of `kind`, with the meetup at `date` as `/api/v1` shows it.
fn assert_recorded(core: &Core, kind: &str, date: &str) {
    let log = core.event_log();
    let last = log.last().unwrap();
    let found = core.call("GET", &format!("/meetups?date={date}:00"), &[], None);
    assert_eq!(
        (&last["type"], &last["meetup"]),
        (&json!(kind), &found.json[0])
    );
}

/// Each body posted as the result of the meetup at its date is refused as given, and none
/// changes the meetup or records an event.
fn assert_refusals(core: &Core, refusals: &[((String, Value), u16, &str, Value)]) {
    let (before, log) = (core.data(FILE), core.event_log());
    for ((date, body), status, code, params) in refusals {
        let reply = core.page("POST", &result(date), Some(body.clone()));
        assert_error(&reply, *status, code, params.clone());
    }
    assert_eq!((core.data(FILE), core.event_log()), (before, log));
}

/// The page-API path of the result of the meetup at `date`.
fn result(date: &str) -> String {
    format!("/api/matches/{date}/result")
}
