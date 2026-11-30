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

//! `/settings` and `/players`, and the bearer token every operation needs; and the page
//! API `/manage` keeps the players with, `/api/players`. Every write is checked in
//! `data/players.json` too.

use pyball_contract::{Core, Reply, player};
use serde_json::{Value, json};

const UNKNOWN: &str = "00000000-0000-4000-8000-000000000099";

#[test]
fn settings_are_the_club_display_settings() {
    let core = Core::start();
    let reply = core.call("GET", "/settings", &[], None);
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.json,
        json!({ "display_date_format": "%Y-%m-%d %H:%M", "locale": "en_US.UTF-8" })
    );
}

#[test]
fn players_lists_every_player_in_the_data() {
    let core = Core::start();
    let reply = core.call("GET", "/players", &[], None);
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json, core.data("players.json")["players"]);
    assert_eq!(reply.json[12]["id"], player(13));
}

#[test]
fn a_missing_or_wrong_token_is_unauthorized() {
    let core = Core::start();
    for path in ["/settings", "/players"] {
        for token in [None, Some("wrong")] {
            core.assert_unauthorized("GET", path, token);
        }
    }
}

#[test]
fn the_page_api_lists_every_player_in_the_data() {
    let core = Core::start();
    let reply = core.page("GET", "/api/players", None);
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json, core.data("players.json")["players"]);
}

#[test]
fn a_new_player_is_trimmed_defaults_to_substitute_and_is_appended() {
    let core = Core::start();
    let body = json!({ "name": "  Óscar ", "position": "delantero" });
    let reply = core.page("POST", "/api/players", Some(body));
    assert_eq!(reply.status, 201, "{reply:?}");
    let expected = json!({
        "id": reply.json["id"], "name": "Óscar", "group": "substitute", "position": "delantero",
    });
    assert_eq!(reply.json, expected);
    let players = players(&core);
    assert_eq!(players.len(), 15);
    assert_eq!(players[14], expected);
}

#[test]
fn a_new_player_takes_the_given_group_and_no_position() {
    let core = Core::start();
    let body = json!({ "name": "Óscar", "group": "regular" });
    let reply = core.page("POST", "/api/players", Some(body));
    assert_eq!(reply.status, 201, "{reply:?}");
    let expected = json!({
        "id": reply.json["id"], "name": "Óscar", "group": "regular", "position": null,
    });
    assert_eq!(reply.json, expected);
    assert_eq!(players(&core)[14], expected);
}

#[test]
fn a_new_player_with_a_taken_name_in_any_case_is_a_conflict() {
    let core = Core::start();
    let before = players(&core);
    for (name, trimmed) in [
        ("Álvaro", "Álvaro"),
        ("  ÁLVARO ", "ÁLVARO"),
        ("álvaro", "álvaro"),
    ] {
        let reply = core.page("POST", "/api/players", Some(json!({ "name": name })));
        assert_error(
            &reply,
            409,
            &format!("A player named \"{trimmed}\" already exists"),
        );
    }
    assert_eq!(players(&core), before);
}

#[test]
fn a_taken_name_is_in_double_quotes_whatever_it_holds() {
    let core = Core::start();
    for name in ["O'Neil", "Juan \"el Rápido\""] {
        let first = core.page("POST", "/api/players", Some(json!({ "name": name })));
        assert_eq!(first.status, 201, "{first:?}");
        let reply = core.page("POST", "/api/players", Some(json!({ "name": name })));
        assert_error(
            &reply,
            409,
            &format!("A player named \"{name}\" already exists"),
        );
    }
}

#[test]
fn an_invalid_new_player_is_rejected() {
    let core = Core::start();
    let before = players(&core);
    for (body, detail) in [
        (json!({ "name": "   " }), "Name cannot be empty"),
        (
            json!({ "name": "Óscar", "group": "titular" }),
            "Group must be 'regular' or 'substitute'",
        ),
        (
            json!({ "name": "Óscar", "position": "líbero" }),
            "Invalid position: \"líbero\"",
        ),
    ] {
        assert_error(&core.page("POST", "/api/players", Some(body)), 422, detail);
    }
    for (body, loc, kind) in [
        (json!({}), json!(["body", "name"]), "missing"),
        (json!({ "name": 7 }), json!(["body", "name"]), "string_type"),
        (
            json!({ "name": null }),
            json!(["body", "name"]),
            "string_type",
        ),
        (
            json!({ "name": "Óscar", "group": null }),
            json!(["body", "group"]),
            "string_type",
        ),
        (json!([]), json!(["body"]), "model_attributes_type"),
    ] {
        let reply = core.page("POST", "/api/players", Some(body));
        assert_validation_error(&reply, &loc, kind);
    }
    assert_eq!(players(&core), before);
}

#[test]
fn editing_a_player_renames_and_regroups_them_in_place() {
    let core = Core::start();
    let id = player(2);
    let body = json!({ "name": " Bruno M. ", "group": "substitute", "position": null });
    let reply = core.page("POST", &format!("/api/players/{id}/edit"), Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    let expected = json!({ "id": id, "name": "Bruno M.", "group": "substitute", "position": null });
    assert_eq!(reply.json, expected);
    let players = players(&core);
    assert_eq!(players.len(), 14);
    assert_eq!(players[1], expected);
}

#[test]
fn a_player_keeps_their_own_name_in_another_case() {
    let core = Core::start();
    let id = player(2);
    let body = json!({ "name": "BRUNO", "group": "regular", "position": "portero" });
    let reply = core.page("POST", &format!("/api/players/{id}/edit"), Some(body));
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(players(&core)[1]["name"], "BRUNO");
}

#[test]
fn renaming_to_another_players_name_is_a_conflict() {
    let core = Core::start();
    let before = players(&core);
    let body = json!({ "name": "carlos", "group": "regular", "position": null });
    let reply = core.page(
        "POST",
        &format!("/api/players/{}/edit", player(2)),
        Some(body),
    );
    assert_error(
        &reply,
        409,
        "Name 'carlos' is already taken by another player",
    );
    assert_eq!(players(&core), before);
}

#[test]
fn an_invalid_edit_is_rejected() {
    let core = Core::start();
    let before = players(&core);
    let valid = json!({ "name": "Bruno", "group": "regular", "position": null });
    let edit =
        |id: &str, body: Value| core.page("POST", &format!("/api/players/{id}/edit"), Some(body));
    let not_found = format!("Player with id '{UNKNOWN}' not found");
    assert_error(&edit(UNKNOWN, valid.clone()), 404, &not_found);
    let malformed = "Invalid player ID format: 'not-a-uuid'";
    assert_error(&edit("not-a-uuid", valid.clone()), 422, malformed);
    for (body, detail) in [
        (
            json!({ "name": " ", "group": "regular" }),
            "Name cannot be empty",
        ),
        (
            json!({ "name": "Bruno", "group": "titular" }),
            "Group must be 'regular' or 'substitute'",
        ),
        (
            json!({ "name": "Bruno", "group": "regular", "position": "líbero" }),
            "Invalid position: \"líbero\"",
        ),
    ] {
        assert_error(&edit(&player(2), body), 422, detail);
    }
    for (body, field) in [
        (json!({ "name": "Bruno" }), "group"),
        (json!({ "group": "regular" }), "name"),
    ] {
        assert_validation_error(&edit(&player(2), body), &json!(["body", field]), "missing");
    }
    assert_eq!(players(&core), before);
}

#[test]
fn deleting_a_player_removes_them_from_the_data() {
    let core = Core::start();
    let id = player(3);
    let reply = core.page("DELETE", &format!("/api/players/{id}"), None);
    assert_eq!(reply.status, 200, "{reply:?}");
    assert_eq!(reply.json, json!({ "status": "deleted", "id": id }));
    let players = players(&core);
    assert_eq!(players.len(), 13);
    assert!(players.iter().all(|p| p["id"] != id.as_str()));
}

#[test]
fn deleting_an_unknown_or_malformed_id_is_rejected() {
    let core = Core::start();
    let before = players(&core);
    let unknown = core.page("DELETE", &format!("/api/players/{UNKNOWN}"), None);
    assert_error(
        &unknown,
        404,
        &format!("Player with id '{UNKNOWN}' not found"),
    );
    let malformed = core.page("DELETE", "/api/players/not-a-uuid", None);
    assert_error(&malformed, 422, "Invalid player ID format: 'not-a-uuid'");
    assert_eq!(players(&core), before);
}

#[test]
fn the_page_api_needs_the_manage_cookie() {
    let core = Core::start();
    let response = core.page_request("GET", "/api/players").send().unwrap();
    assert_eq!(response.status(), 401);
}

fn players(core: &Core) -> Vec<Value> {
    core.data("players.json")["players"]
        .as_array()
        .unwrap()
        .clone()
}

/// A refusal with `status` and `detail`, the text `/manage` shows.
fn assert_error(reply: &Reply, status: u16, detail: &str) {
    assert_eq!(reply.status, status, "{reply:?}");
    assert_eq!(reply.json, json!({ "detail": detail }));
}

/// A body the page API could not read: a 422 whose one problem is `kind` at `loc`. Its
/// `msg` is each core's own wording.
fn assert_validation_error(reply: &Reply, loc: &Value, kind: &str) {
    assert_eq!(reply.status, 422, "{reply:?}");
    let problems = reply.json["detail"].as_array().expect("a list of problems");
    assert_eq!(problems.len(), 1, "{reply:?}");
    assert_eq!(
        (&problems[0]["loc"], &problems[0]["type"]),
        (loc, &json!(kind))
    );
}
