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
        json!({ "display_date_format": "%Y-%m-%d %H:%M", "locale": "C.UTF-8" })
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
    for name in ["Álvaro", "  ÁLVARO ", "álvaro"] {
        let reply = core.page("POST", "/api/players", Some(json!({ "name": name })));
        assert_error(&reply, 409);
    }
    assert_eq!(players(&core), before);
}

#[test]
fn an_invalid_new_player_is_rejected() {
    let core = Core::start();
    let before = players(&core);
    for body in [
        json!({ "name": "   " }),
        json!({ "name": "Óscar", "group": "titular" }),
        json!({ "name": "Óscar", "position": "líbero" }),
    ] {
        assert_error(&core.page("POST", "/api/players", Some(body)), 422);
    }
    for body in [json!({}), json!({ "name": 7 }), json!([])] {
        assert_validation_error(&core.page("POST", "/api/players", Some(body)));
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
    assert_error(&reply, 409);
    assert_eq!(players(&core), before);
}

#[test]
fn an_invalid_edit_is_rejected() {
    let core = Core::start();
    let before = players(&core);
    let valid = json!({ "name": "Bruno", "group": "regular", "position": null });
    let edit =
        |id: &str, body: Value| core.page("POST", &format!("/api/players/{id}/edit"), Some(body));
    assert_error(&edit(UNKNOWN, valid.clone()), 404);
    assert_error(&edit("not-a-uuid", valid.clone()), 422);
    for body in [
        json!({ "name": " ", "group": "regular" }),
        json!({ "name": "Bruno", "group": "titular" }),
        json!({ "name": "Bruno", "group": "regular", "position": "líbero" }),
    ] {
        assert_error(&edit(&player(2), body), 422);
    }
    for body in [json!({ "name": "Bruno" }), json!({ "group": "regular" })] {
        assert_validation_error(&edit(&player(2), body));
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
    assert_error(
        &core.page("DELETE", &format!("/api/players/{UNKNOWN}"), None),
        404,
    );
    assert_error(&core.page("DELETE", "/api/players/not-a-uuid", None), 422);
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

/// A refusal with `status` and a text `detail`, the one `/manage` shows.
fn assert_error(reply: &Reply, status: u16) {
    assert_eq!(reply.status, status, "{reply:?}");
    assert!(reply.json["detail"].is_string(), "{reply:?}");
}

/// A body the page API could not read: a 422 whose `detail` lists the problems.
fn assert_validation_error(reply: &Reply) {
    assert_eq!(reply.status, 422, "{reply:?}");
    assert!(reply.json["detail"].is_array(), "{reply:?}");
}
