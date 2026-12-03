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

//! The meetups page API `/manage` keeps meetups with, `/api/meetups/*`: the active meetup and
//! the history, creating, moving, relocating, cancelling and closing a meetup, its
//! capacity and substitute search, and reading a pasted callup. Every write is checked in
//! `data/meetups/` and `data/events.jsonl` too.

use chrono::{Datelike, Duration, Local, NaiveTime, Weekday};
use pyball_contract::{Core, assert_error, open_meetup, player};
use serde_json::{Value, json};

const DATE: &str = "2026-12-02T20:00";
const CLOSED_DATE: &str = "2026-11-25T20:00";

#[test]
fn there_is_no_active_meetup_without_an_open_one() {
    let core = Core::start();
    let reply = core.page("GET", "/api/meetups/active", None);
    assert_error(&reply, 404, "No active meetup found");
}

#[test]
fn the_active_meetup_lists_its_players_ignoring_case_and_accents() {
    let core = Core::start();
    let alba = core.page("POST", "/api/players", Some(json!({ "name": "alba" })));
    let alba = alba.json["id"].as_str().unwrap().to_owned();
    let ids = [player(9), player(2), alba.clone(), player(1)];
    create(&core, DATE, &ids);
    let reply = core.page("GET", "/api/meetups/active", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    let alba = json!({ "id": alba, "name": "alba", "position": null });
    assert_eq!(
        reply.json,
        json!({
            "date": DATE, "location": "Campo", "teams": null, "signupOpen": true,
            "capacity": 10, "substituteSearch": false,
            "players": [alba, entry(&core, 1), entry(&core, 2), entry(&core, 9)],
        })
    );
}

#[test]
fn the_active_meetup_shows_its_teams_in_the_club_colors() {
    let core = Core::start();
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(3, false));
    let reply = core.page("GET", "/api/meetups/active", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    let names = |ns: [u32; 3]| -> Vec<Value> { ns.iter().map(|&n| name(&core, n)).collect() };
    assert_eq!(
        reply.json["teams"],
        json!({
            "teamA": names([1, 2, 3]), "teamB": names([4, 5, 6]), "teamC": names([7, 8, 9]),
            "nameA": "Blanco", "nameB": "Negro", "nameC": "Rojo",
            "emojiA": "⚪", "emojiB": "⚫", "emojiC": "🔴",
            "colorA": "#e4e4e7", "colorB": "#27272a", "colorC": "#b91c1c",
            "colorTextA": "#27272a", "colorTextB": "#e4e4e7", "colorTextC": "#fff1f2",
            "goalkeeperA": player(1), "goalkeeperB": null, "goalkeeperC": null,
            "matchUrl": "http://localhost/match", "hasRecordedResults": false,
        })
    );
    assert_eq!(reply.json["signupOpen"], false);
    assert_eq!(reply.json["players"].as_array().unwrap().len(), 9);
}

#[test]
fn the_history_lists_closed_meetups_newest_first() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let mut later = open_meetup(2, false);
    later["date"] = json!("2026-12-09T20:00:00");
    later["id"] = json!("10000000-0000-4000-8000-000000000003");
    later["closed"] = json!(true);
    core.write_data("meetups/2026-12-09T20:00.json", &later);
    let reply = core.page("GET", "/api/meetups/closed", None);
    assert_eq!(
        reply.json,
        json!([
            { "date": "2026-12-09T20:00", "location": "Campo" },
            { "date": CLOSED_DATE, "location": "Campo" },
        ])
    );
}

#[test]
fn creating_a_meetup_saves_it_with_the_club_defaults_and_records_it() {
    let core = Core::start();
    let ids = [player(2), player(1), player(2)];
    let reply = create(&core, DATE, &ids);
    assert_eq!(
        reply,
        json!({
            "date": DATE, "location": "Campo", "teams": null, "signupOpen": true,
            "capacity": 10, "substituteSearch": false,
            "players": [entry(&core, 1), entry(&core, 2)],
        })
    );
    let saved = core.data("meetups/2026-12-02T20:00.json");
    assert_eq!(saved["players"], json!([player(2), player(1)]));
    let log = core.event_log();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0]["type"], "meetup.created");
    assert_eq!(log[0]["meetup"]["id"], saved["id"]);
}

#[test]
fn creating_over_a_meetup_resets_its_roster_and_teams() {
    let core = Core::start();
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(2, false));
    let reply = create(&core, DATE, &[player(3)]);
    assert_eq!(reply["players"], json!([entry(&core, 3)]));
    let saved = core.data("meetups/2026-12-02T20:00.json");
    assert_eq!(
        (&saved["id"], &saved["players"], &saved["teams"]),
        (
            &open_meetup(2, false)["id"],
            &json!([player(3)]),
            &Value::Null
        )
    );
    assert_eq!(core.event_log()[0]["type"], "meetup.roster_replaced");
}

#[test]
fn creating_is_refused_when_it_cannot_apply() {
    let core = Core::start();
    let body = |date: &str, ids: Value| json!({ "date": date, "player_ids": ids });
    let closed = core.page("POST", "/api/meetups", Some(body(CLOSED_DATE, json!([]))));
    assert_error(&closed, 409, "Match already finished, cannot reset");
    let bad_date = core.page("POST", "/api/meetups", Some(body("mañana", json!([]))));
    assert_error(
        &bad_date,
        422,
        "Invalid date format. Use ISO 8601: YYYY-MM-DDTHH:MM",
    );
    let bad_id = core.page("POST", "/api/meetups", Some(body(DATE, json!(["x"]))));
    assert_error(&bad_id, 422, "Invalid player ID format: 'x'");
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(3, true));
    let played = core.page("POST", "/api/meetups", Some(body(DATE, json!([]))));
    assert_error(
        &played,
        409,
        "Meetup has a recorded result, cannot reset the roster",
    );
    assert!(core.event_log().is_empty());
}

#[test]
fn the_next_meetup_is_created_at_the_club_weekday_and_hour() {
    let core = Core::start();
    let reply = core.page("POST", "/api/meetups/next", None);
    assert_eq!(reply.status, 200, "{reply:?}");
    // Either side of midnight, should the call cross it.
    let after = next_wednesday();
    let date = reply.json["date"].as_str().unwrap().to_owned();
    assert!([after.clone(), next_wednesday()].contains(&date), "{date}");
    assert_eq!(
        reply.json,
        json!({
            "date": date, "location": "Campo", "players": [], "teams": null,
            "signupOpen": true, "capacity": 10, "substituteSearch": false,
        })
    );
    assert_eq!(core.event_log()[0]["type"], "meetup.created");
    let again = core.page("POST", "/api/meetups/next", None);
    assert_error(
        &again,
        409,
        "A meetup already exists at the next default date",
    );
}

#[test]
fn moving_a_meetup_renames_its_file_and_records_the_previous_date() {
    let core = Core::start();
    create(&core, DATE, &[player(1)]);
    let body = json!({ "date": "2026-12-03T19:30" });
    let reply = core.page("PATCH", &meetup(DATE), Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(reply.json["date"], "2026-12-03T19:30");
    assert_eq!(reply.json["location"], "Campo");
    assert!(!core.data_path("meetups/2026-12-02T20:00.json").exists());
    let saved = core.data("meetups/2026-12-03T19:30.json");
    assert_eq!(saved["date"], "2026-12-03T19:30:00");
    let event = &core.event_log()[1];
    assert_eq!(event["type"], "meetup.date_changed");
    assert_eq!(event["previous_date"], "2026-12-02T20:00:00");
    assert_eq!(event["meetup"]["date"], "2026-12-03T19:30:00");
}

#[test]
fn moving_a_meetup_is_refused_when_it_cannot_apply() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let body = |new: &str| Some(json!({ "date": new }));
    let missing = core.page("PATCH", &meetup("2026-12-04T20:00"), body(DATE));
    assert_error(&missing, 404, "No meetup found at the given date");
    let taken = core.page("PATCH", &meetup(DATE), body(CLOSED_DATE));
    assert_error(&taken, 409, "A meetup already exists at that date");
    let closed = core.page("PATCH", &meetup(CLOSED_DATE), body("2026-12-05T20:00"));
    assert_error(
        &closed,
        409,
        "Match already finished, cannot change the date",
    );
    let invalid = core.page("PATCH", &meetup(DATE), body("luego"));
    assert_error(
        &invalid,
        422,
        "Invalid date format. Use ISO 8601: YYYY-MM-DDTHH:MM",
    );
    let same = core.page("PATCH", &meetup(DATE), body(DATE));
    assert_eq!(same.status, 200, "its own date is no move: {same:?}");
    assert_eq!(core.event_log().len(), 1);
}

#[test]
fn the_location_changes_trimmed_and_is_recorded() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let body = json!({ "location": "  Pista 2 " });
    let reply = core.page("PATCH", &meetup(DATE), Some(body));
    assert_eq!(reply.json["location"], "Pista 2", "{reply:?}");
    assert_eq!(
        core.data("meetups/2026-12-02T20:00.json")["location"],
        "Pista 2"
    );
    assert_eq!(core.event_log()[1]["type"], "meetup.location_changed");
    let same = json!({ "location": "Pista 2" });
    core.page("PATCH", &meetup(DATE), Some(same));
    assert_eq!(
        core.event_log().len(),
        2,
        "an unchanged location announces nothing"
    );
}

#[test]
fn the_location_change_is_refused_when_it_cannot_apply() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let body = |location: &str| Some(json!({ "location": location }));
    let empty = core.page("PATCH", &meetup(DATE), body("  "));
    assert_error(&empty, 422, "Location cannot be empty");
    let missing = core.page("PATCH", &meetup("2026-12-04T20:00"), body("X"));
    assert_error(&missing, 404, "No meetup found at the given date");
    let closed = core.page("PATCH", &meetup(CLOSED_DATE), body("X"));
    assert_error(
        &closed,
        409,
        "Match already finished, cannot change the location",
    );
    assert_eq!(core.event_log().len(), 1);
}

#[test]
fn one_patch_moves_relocates_and_resizes_or_changes_nothing() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let refused = json!({ "date": "2026-12-03T19:30", "location": "Pista 2", "capacity": 1 });
    let reply = core.page("PATCH", &meetup(DATE), Some(refused));
    assert_error(&reply, 422, "Capacity must be at least 2");
    let saved = core.data("meetups/2026-12-02T20:00.json");
    assert_eq!(
        (&saved["location"], &saved["capacity"]),
        (&json!("Campo"), &json!(10))
    );
    assert!(!core.data_path("meetups/2026-12-03T19:30.json").exists());
    let all = json!({ "date": "2026-12-03T19:30", "location": "Pista 2", "capacity": 12 });
    let reply = core.page("PATCH", &meetup(DATE), Some(all));
    assert_eq!(reply.status, 200, "{reply:?}");
    let saved = core.data("meetups/2026-12-03T19:30.json");
    assert_eq!(
        (&saved["location"], &saved["capacity"]),
        (&json!("Pista 2"), &json!(12))
    );
    let types: Vec<Value> = core.event_log().iter().map(|e| e["type"].clone()).collect();
    assert_eq!(
        types,
        [
            "meetup.created",
            "meetup.date_changed",
            "meetup.location_changed",
            "meetup.capacity_changed"
        ]
    );
}

#[test]
fn cancelling_deletes_the_active_meetup_and_records_it() {
    let core = Core::start();
    create(&core, DATE, &[]);
    let reply = core.page("DELETE", "/api/meetups/active", None);
    assert_eq!(reply.json, json!({ "status": "cancelled", "date": DATE }));
    assert!(!core.data_path("meetups/2026-12-02T20:00.json").exists());
    assert_eq!(core.event_log()[1]["type"], "meetup.cancelled");
    let again = core.page("DELETE", "/api/meetups/active", None);
    assert_error(&again, 404, "No active meetup to cancel");
}

#[test]
fn a_meetup_with_a_recorded_result_is_not_cancelled() {
    let core = Core::start();
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(3, true));
    let reply = core.page("DELETE", "/api/meetups/active", None);
    assert_error(&reply, 409, "Meetup has a recorded result, cannot cancel");
    assert!(core.data_path("meetups/2026-12-02T20:00.json").exists());
}

#[test]
fn closing_drops_the_pending_match_and_records_it() {
    let core = Core::start();
    let mut meetup = open_meetup(3, true);
    meetup["matches"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "teams_playing": ["A", "C"], "result": null }));
    core.write_data("meetups/2026-12-02T20:00.json", &meetup);
    let reply = core.page("POST", "/api/meetups/active/close", None);
    assert_eq!(reply.json, json!({ "status": "closed", "date": DATE }));
    let saved = core.data("meetups/2026-12-02T20:00.json");
    assert_eq!(saved["closed"], true);
    assert_eq!(saved["matches"], open_meetup(3, true)["matches"]);
    let log = core.event_log();
    assert_eq!(log[0]["type"], "meetup.closed");
    assert_eq!(log[0]["meetup"]["closed"], true);
    let again = core.page("POST", "/api/meetups/active/close", None);
    assert_error(&again, 404, "No active meetup to close");
}

#[test]
fn the_capacity_changes_and_answers_the_active_meetup() {
    let core = Core::start();
    create(&core, DATE, &[player(1)]);
    let body = |capacity: i64| Some(json!({ "capacity": capacity }));
    let reply = core.page("PATCH", &meetup(DATE), body(12));
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(reply.json["capacity"], 12);
    assert_eq!(core.data("meetups/2026-12-02T20:00.json")["capacity"], 12);
    assert_eq!(core.event_log()[1]["type"], "meetup.capacity_changed");
    core.page("PATCH", &meetup(DATE), body(12));
    assert_eq!(
        core.event_log().len(),
        2,
        "an unchanged capacity announces nothing"
    );
    let small = core.page("PATCH", &meetup(DATE), body(1));
    assert_error(&small, 422, "Capacity must be at least 2");
    let missing = core.page("PATCH", &meetup("2026-12-04T20:00"), body(12));
    assert_error(&missing, 404, "No meetup found at the given date");
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(2, false));
    let teams = core.page("PATCH", &meetup(DATE), body(12));
    assert_error(&teams, 409, "The meetup already has teams.");
}

#[test]
fn the_substitute_search_opens_once_and_closes_once() {
    let core = Core::start();
    create(&core, DATE, &[player(1)]);
    let search = search(DATE);
    let open = core.page("PUT", &search, None);
    assert_eq!(open.json["substituteSearch"], true, "{open:?}");
    let again = core.page("PUT", &search, None);
    assert_eq!(again.json, open.json);
    let closed = core.page("DELETE", &search, None);
    assert_eq!(closed.json["substituteSearch"], false);
    let again = core.page("DELETE", &search, None);
    assert_eq!(again.json, closed.json);
    let types: Vec<Value> = core.event_log().iter().map(|e| e["type"].clone()).collect();
    assert_eq!(
        types,
        [
            "meetup.created",
            "substitute_search.opened",
            "substitute_search.closed"
        ]
    );
}

#[test]
fn the_substitute_search_is_refused_when_it_cannot_open() {
    let core = Core::start();
    let ids: Vec<String> = (1..=10).map(player).collect();
    create(&core, DATE, &ids);
    let full = core.page("PUT", &search(DATE), None);
    assert_error(&full, 409, "The roster already has 10 of 10 players.");
    let missing = core.page("PUT", &search("2026-12-04T20:00"), None);
    assert_error(&missing, 404, "No meetup found at the given date");
    let missing = core.page("DELETE", &search("2026-12-04T20:00"), None);
    assert_error(&missing, 404, "No meetup found at the given date");
    core.write_data("meetups/2026-12-02T20:00.json", &open_meetup(2, false));
    let teams = core.page("PUT", &search(DATE), None);
    assert_error(&teams, 409, "The meetup already has teams.");
}

#[test]
fn a_pasted_callup_matches_its_players_and_reads_its_date() {
    let core = Core::start();
    let text = "📅 *Convocatoria:* `2026-12-02 21:30`\n📍 *Campo*\n\n1. alvaro\n\
                2. Brunoo (portero)\n3. Zzz\nReservas\n- Nico";
    let reply = core.page("POST", "/api/callups/parse", Some(json!({ "text": text })));
    assert_eq!(reply.status, 200, "{reply:?}");
    let found = |raw: &str, n: u32, confidence: f64| {
        json!({
            "raw": raw, "player_id": player(n), "name": name(&core, n),
            "confidence": confidence, "candidates": [],
        })
    };
    let candidate = |n: u32, confidence: f64| json!({ "player_id": player(n), "name": name(&core, n), "confidence": confidence });
    // An exact name, ignoring case, is sure; one sure match is taken; else the best three.
    assert_eq!(
        reply.json,
        json!({
            "date": "2026-12-02T21:30",
            "titulars": [
                {
                    "raw": "alvaro", "player_id": null, "name": null,
                    "confidence": 0.8333333333333334,
                    "candidates": [
                        candidate(1, 0.8333333333333334), candidate(3, 0.5), candidate(13, 0.5),
                    ],
                },
                found("Brunoo (portero)", 2, 0.9090909090909091),
                { "raw": "Zzz", "player_id": null, "name": null, "confidence": 0.0, "candidates": [] },
            ],
            "reserves": [found("Nico", 14, 1.0)],
        })
    );
}

#[test]
fn a_callup_date_is_read_in_the_locale_language() {
    let format = "%A %-d %B %Y";
    let spanish = Core::start_with_env(&[
        ("PYBALL_CORE_LOCALE", "es_ES.UTF-8"),
        ("PYBALL_CORE_DISPLAY_DATE_FORMAT", format),
    ]);
    let english = Core::start_with_env(&[("PYBALL_CORE_DISPLAY_DATE_FORMAT", format)]);
    let parse = |core: &Core, text: &str| {
        core.page("POST", "/api/callups/parse", Some(json!({ "text": text })))
    };
    let reply = parse(
        &spanish,
        "Convocatoria: Miércoles 2 Diciembre 2026\n1. Hugo",
    );
    assert_eq!(reply.json["date"], DATE, "{reply:?}");
    let reply = parse(&english, "Wednesday 2 December 2026\n1. Hugo");
    assert_eq!(reply.json["date"], DATE, "{reply:?}");
    let reply = parse(&english, "Miércoles 2 Diciembre 2026\n1. Hugo");
    assert_error(&reply, 422, "Cannot read the callup date");
    let reply = parse(&spanish, "1. Hugo\n2. Iván");
    assert_error(&reply, 422, "Cannot read the callup date");
}

#[test]
fn the_meetups_page_api_needs_the_manage_cookie() {
    let core = Core::start();
    for (method, path) in [
        ("GET", "/api/meetups/active"),
        ("GET", "/api/meetups/closed"),
        ("POST", "/api/meetups/next"),
    ] {
        let response = core.page_request(method, path).send().unwrap();
        assert_eq!(response.status(), 401, "{method} {path}");
    }
}

/// Create (or reset) the meetup at `date` with `ids` through `/manage` and return its reply.
fn create(core: &Core, date: &str, ids: &[String]) -> Value {
    let body = json!({ "date": date, "player_ids": ids });
    let reply = core.page("POST", "/api/meetups", Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    reply.json
}

/// Fixture player `n` as a roster lists them.
fn entry(core: &Core, n: u32) -> Value {
    let player = &core.data("players.json")["players"][n as usize - 1];
    json!({ "id": player["id"], "name": player["name"], "position": player["position"] })
}

fn name(core: &Core, n: u32) -> Value {
    core.data("players.json")["players"][n as usize - 1]["name"].clone()
}

/// The coming Wednesday at 20:00 in the local time zone, never today, as the page API
/// writes dates.
pub fn next_wednesday() -> String {
    let today = Local::now().date_naive();
    let days =
        (Weekday::Wed.num_days_from_monday() + 7 - today.weekday().num_days_from_monday()) % 7;
    let date = today + Duration::days(if days == 0 { 7 } else { days.into() });
    let time = NaiveTime::from_hms_opt(20, 0, 0).unwrap();
    date.and_time(time).format("%Y-%m-%dT%H:%M").to_string()
}

/// The page-API path of the meetup at `date`.
fn meetup(date: &str) -> String {
    format!("/api/meetups/{date}")
}

/// The page-API path of the substitute search of the meetup at `date`.
fn search(date: &str) -> String {
    format!("{}/substitute-search", meetup(date))
}
