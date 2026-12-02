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

//! The teams page API `/manage` makes teams with: generating them with an algorithm,
//! assigning them by hand and destroying them. Every write is checked in `data/meetups/`
//! and `data/events.jsonl` too.

use pyball_contract::{Core, Reply, assert_error, assert_validation_error, open_meetup, player};
use serde_json::{Value, json};

const DATE: &str = "2026-12-02T20:00";
const FILE: &str = "meetups/2026-12-02T20:00.json";
const CLOSED_DATE: &str = "2026-11-25T20:00";
const UNKNOWN_DATE: &str = "2026-12-09T20:00";
const GENERATE: &str = "/api/meetup/generate-teams";
const ASSIGN: &str = "/api/meetup/assign-teams";
const DESTROY: &str = "/api/meetup/destroy-teams";

#[test]
fn generating_teams_splits_the_roster_and_opens_the_first_match() {
    let bodies = [
        (json!({ "date": DATE }), 2),
        (
            json!({ "date": DATE, "algorithm": "balanceado", "team_count": 3 }),
            3,
        ),
        (
            json!({ "date": DATE, "algorithm": "random", "team_count": 2 }),
            2,
        ),
        (
            json!({ "date": DATE, "algorithm": "random", "team_count": 3 }),
            3,
        ),
    ];
    for (body, count) in bodies {
        let core = Core::start();
        let ids: Vec<String> = (1..=10).map(player).collect();
        create(&core, &ids);
        let reply = core.page("POST", GENERATE, Some(body.clone()));
        assert_active(&core, &reply);
        let saved = core.data(FILE);
        assert_eq!(saved["players"], json!(ids), "{body}");
        assert_teams(&saved, &ids, count);
        if body.get("algorithm").is_none_or(|a| a == "balanceado") {
            // Players 1 and 7 play in goal: the balanced teams get one each.
            let mut keepers: Vec<Value> = saved["teams"]
                .as_array()
                .unwrap()
                .iter()
                .map(|team| team["goalkeeper"].clone())
                .filter(|keeper| !keeper.is_null())
                .collect();
            keepers.sort_by_key(|keeper| keeper.to_string());
            assert_eq!(keepers, [json!(player(1)), json!(player(7))], "{body}");
        }
        assert_recorded(&core, "teams.set");
    }
}

#[test]
fn generating_teams_again_makes_new_ones() {
    let core = Core::start();
    let ids: Vec<String> = (1..=10).map(player).collect();
    create(&core, &ids);
    let three = json!({ "date": DATE, "algorithm": "random", "team_count": 3 });
    core.page("POST", GENERATE, Some(three));
    let two = json!({ "date": DATE, "algorithm": "random", "team_count": 2 });
    let reply = core.page("POST", GENERATE, Some(two));
    assert_active(&core, &reply);
    assert_teams(&core.data(FILE), &ids, 2);
}

#[test]
fn generating_teams_is_refused_without_a_meetup_to_make_them_for() {
    let core = Core::start();
    create(&core, &[player(1)]);
    let refusals = [
        (
            json!({ "date": "x" }),
            422,
            "Invalid date format. Use ISO 8601: YYYY-MM-DDTHH:MM",
        ),
        (
            json!({ "date": UNKNOWN_DATE }),
            404,
            "No meetup found at the given date",
        ),
        (
            json!({ "date": CLOSED_DATE }),
            409,
            "Match already finished, cannot regenerate teams",
        ),
        (
            json!({ "date": DATE, "algorithm": "a dedo" }),
            422,
            "Unknown algorithm 'a dedo'. Available: balanceado, random",
        ),
        (
            json!({ "date": DATE, "team_count": 4 }),
            422,
            "team_count must be 2 or 3",
        ),
        (
            json!({ "date": DATE }),
            422,
            "Need at least 2 players to create teams.",
        ),
    ];
    assert_refusals(&core, GENERATE, &refusals);
    assert_validation_error(
        &core.page("POST", GENERATE, Some(json!({}))),
        &json!(["body", "date"]),
        "missing",
    );
}

#[test]
fn generating_teams_is_refused_once_a_result_is_recorded() {
    let core = Core::start();
    core.write_data(FILE, &open_meetup(3, true));
    let refusals = [(
        json!({ "date": DATE }),
        409,
        "Meetup has a recorded result, cannot regenerate teams",
    )];
    assert_refusals(&core, GENERATE, &refusals);
}

#[test]
fn assigning_teams_sets_them_and_the_roster() {
    let core = Core::start();
    create(&core, &[player(1), player(2), player(13)]);
    let body = json!({
        "date": DATE, "team_a_ids": [player(1), player(2), player(3)],
        "team_b_ids": [player(4), player(5)], "team_a_goalkeeper_id": player(1),
    });
    let reply = core.page("POST", ASSIGN, Some(body));
    assert_active(&core, &reply);
    let saved = core.data(FILE);
    let ids: Vec<String> = (1..=5).map(player).collect();
    assert_eq!(saved["players"], json!(ids));
    assert_eq!(
        saved["teams"],
        json!([
            { "name": "A", "players": [player(1), player(2), player(3)], "goalkeeper": player(1) },
            { "name": "B", "players": [player(4), player(5)], "goalkeeper": null },
        ])
    );
    assert_eq!(
        saved["matches"],
        json!([{ "teams_playing": ["A", "B"], "result": null }])
    );
    assert_recorded(&core, "teams.set");
}

#[test]
fn assigning_three_teams_opens_a_round_of_two_of_them() {
    let core = Core::start();
    create(&core, &[]);
    let body = json!({
        "date": DATE, "team_a_ids": [player(1), player(2)], "team_b_ids": [player(3)],
        "team_c_ids": [player(4), player(5)], "team_c_goalkeeper_id": player(5),
    });
    let reply = core.page("POST", ASSIGN, Some(body));
    assert_active(&core, &reply);
    let saved = core.data(FILE);
    let ids: Vec<String> = (1..=5).map(player).collect();
    assert_teams(&saved, &ids, 3);
    assert_eq!(saved["teams"][2]["goalkeeper"], json!(player(5)));
}

#[test]
fn assigning_teams_again_makes_new_ones() {
    let core = Core::start();
    let mut meetup = open_meetup(3, false);
    meetup["matches"] = json!([{ "teams_playing": ["A", "C"], "result": null }]);
    core.write_data(FILE, &meetup);
    let body = json!({
        "date": DATE, "team_a_ids": [player(1), player(2)], "team_b_ids": [player(3)],
    });
    let reply = core.page("POST", ASSIGN, Some(body));
    assert_active(&core, &reply);
    assert_teams(&core.data(FILE), &[player(1), player(2), player(3)], 2);
}

#[test]
fn assigning_teams_after_a_result_keeps_the_rounds_and_their_number() {
    let core = Core::start();
    let mut meetup = open_meetup(3, true);
    meetup["matches"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "teams_playing": ["A", "C"], "result": null }));
    core.write_data(FILE, &meetup);
    let ids = |ns: [u32; 3]| -> Vec<String> { ns.iter().map(|&n| player(n)).collect() };
    let body = json!({
        "date": DATE, "team_a_ids": ids([1, 2, 4]), "team_b_ids": ids([3, 5, 6]),
        "team_c_ids": ids([7, 8, 9]),
    });
    let reply = core.page("POST", ASSIGN, Some(body));
    assert_active(&core, &reply);
    let saved = core.data(FILE);
    assert_eq!(saved["matches"], meetup["matches"]);
    assert_eq!(saved["teams"][0]["players"], json!(ids([1, 2, 4])));
    let two = json!({ "date": DATE, "team_a_ids": ids([1, 2, 3]), "team_b_ids": ids([4, 5, 6]) });
    let refusals = [(
        two,
        409,
        "Meetup has a recorded result, cannot change the number of teams",
    )];
    assert_refusals(&core, ASSIGN, &refusals);
}

#[test]
fn assigning_teams_is_refused_unless_they_are_even_and_disjoint() {
    let core = Core::start();
    create(&core, &[]);
    let body = |a: &[u32], b: &[u32], c: Option<&[u32]>, keeper: Option<u32>| {
        let ids = |ns: &[u32]| -> Vec<String> { ns.iter().map(|&n| player(n)).collect() };
        json!({
            "date": DATE, "team_a_ids": ids(a), "team_b_ids": ids(b), "team_c_ids": c.map(ids),
            "team_b_goalkeeper_id": keeper.map(player),
        })
    };
    let refusals = [
        (
            body(&[1, 2], &[2, 3], None, None),
            422,
            format!("Jugadores asignados a los dos equipos: {}", player(2)),
        ),
        (
            body(&[1, 2], &[3], Some(&[4, 1]), None),
            422,
            format!("Jugadores asignados a más de un equipo: {}", player(1)),
        ),
        (
            body(&[1, 2, 3], &[4], None, None),
            422,
            "Los equipos deben tener un tamaño similar, máximo 1 de diferencia (3 vs 1)".into(),
        ),
        (
            body(&[1, 2], &[3, 4], None, Some(1)),
            422,
            "El portero debe ser uno de los jugadores de su equipo".into(),
        ),
        (
            json!({ "date": DATE, "team_a_ids": ["x"], "team_b_ids": [player(1)] }),
            422,
            "Invalid player ID format: 'x'".into(),
        ),
        (
            json!({ "date": UNKNOWN_DATE, "team_a_ids": [], "team_b_ids": [] }),
            404,
            "No meetup found at the given date".into(),
        ),
        (
            json!({ "date": CLOSED_DATE, "team_a_ids": [], "team_b_ids": [] }),
            409,
            "Match already finished, cannot reassign teams".into(),
        ),
    ];
    let refusals: Vec<_> = refusals
        .iter()
        .map(|(body, status, detail)| (body.clone(), *status, detail.as_str()))
        .collect();
    assert_refusals(&core, ASSIGN, &refusals);
}

#[test]
fn destroying_teams_reopens_signup() {
    let core = Core::start();
    let mut meetup = open_meetup(2, false);
    meetup["matches"] = json!([{ "teams_playing": ["A", "B"], "result": null }]);
    core.write_data(FILE, &meetup);
    let reply = core.page("POST", DESTROY, Some(json!({ "date": DATE })));
    assert_active(&core, &reply);
    assert_eq!(reply.json["signupOpen"], true);
    let saved = core.data(FILE);
    assert_eq!(
        (&saved["teams"], &saved["matches"], &saved["players"]),
        (&Value::Null, &json!([]), &meetup["players"])
    );
    assert_recorded(&core, "teams.dropped");
}

#[test]
fn destroying_teams_is_refused_without_teams_or_once_a_result_is_recorded() {
    let core = Core::start();
    create(&core, &[player(1)]);
    let refusals = [
        (
            json!({ "date": "x" }),
            422,
            "Invalid date format. Use ISO 8601: YYYY-MM-DDTHH:MM",
        ),
        (
            json!({ "date": UNKNOWN_DATE }),
            404,
            "No meetup found at the given date",
        ),
        (
            json!({ "date": DATE }),
            409,
            "Cannot destroy teams: meetup has no teams",
        ),
    ];
    assert_refusals(&core, DESTROY, &refusals);
    let core = Core::start();
    core.write_data(FILE, &open_meetup(2, true));
    let refusals = [(
        json!({ "date": DATE }),
        409,
        "Cannot destroy teams: a match result is already recorded",
    )];
    assert_refusals(&core, DESTROY, &refusals);
}

/// Create the meetup on [`DATE`] with `ids` signed up.
fn create(core: &Core, ids: &[String]) {
    let body = json!({ "date": DATE, "player_ids": ids });
    let reply = core.page("POST", "/api/meetup/create", Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
}

/// `reply` is a success showing the active meetup.
fn assert_active(core: &Core, reply: &Reply) {
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(
        reply.json,
        core.page("GET", "/api/meetup/active", None).json
    );
}

/// `meetup` has `count` teams, named A on, of sizes at most one apart, that hold `ids`
/// between them, each goalkeeper in its own team; its one match, pending, is between two
/// of them.
fn assert_teams(meetup: &Value, ids: &[String], count: usize) {
    let teams = meetup["teams"].as_array().expect("teams");
    let names: Vec<&Value> = teams.iter().map(|team| &team["name"]).collect();
    assert_eq!(json!(names), json!(["A", "B", "C"][..count]));
    let sizes: Vec<usize> = teams
        .iter()
        .map(|team| team["players"].as_array().unwrap().len())
        .collect();
    let (smallest, largest) = (sizes.iter().min().unwrap(), sizes.iter().max().unwrap());
    assert!(largest - smallest <= 1, "uneven teams: {sizes:?}");
    let mut assigned: Vec<String> = teams
        .iter()
        .flat_map(|team| team["players"].as_array().unwrap())
        .map(|id| id.as_str().unwrap().to_owned())
        .collect();
    assigned.sort();
    let mut expected = ids.to_vec();
    expected.sort();
    assert_eq!(assigned, expected);
    for team in teams {
        let keeper = &team["goalkeeper"];
        assert!(keeper.is_null() || team["players"].as_array().unwrap().contains(keeper));
    }
    let matches = meetup["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 1, "{matches:?}");
    assert_eq!(matches[0]["result"], Value::Null);
    let playing = matches[0]["teams_playing"].as_array().unwrap();
    assert!(playing[0] != playing[1] && playing.iter().all(|team| names.contains(&team)));
}

/// The one write recorded `kind` with the meetup as `/api/v1/meetups/active` shows it.
fn assert_recorded(core: &Core, kind: &str) {
    let log = core.event_log();
    let last = log.last().unwrap();
    assert_eq!(last["type"], kind);
    assert_eq!(
        last["meetup"],
        core.call("GET", "/meetups/active", &[], None).json
    );
}

/// Each body posted to `path` is refused as given, and none changes the meetup or records
/// an event.
fn assert_refusals(core: &Core, path: &str, refusals: &[(Value, u16, &str)]) {
    let (before, log) = (core.data(FILE), core.event_log());
    for (body, status, detail) in refusals {
        assert_error(
            &core.page("POST", path, Some(body.clone())),
            *status,
            detail,
        );
    }
    assert_eq!((core.data(FILE), core.event_log()), (before, log));
}
