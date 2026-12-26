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

//! The signup page: `/api/signup/*`, opened by the shared link or by a claim on a name.

use crate::harness::{Core, Reply, assert_error, player, wait_until};
use serde_json::{Value, json};

/// The token of the shared link.
const TOKEN: &str = "signup-0123456789-0123456789-012";
/// The cookie the shared link leaves.
const LINK: &str = "pyball_signup_token=signup-0123456789-0123456789-012";

/// A core with the signup page on, its link's token [`TOKEN`].
fn start() -> Core {
    Core::start_with_env(&[
        ("PYBALL_CORE_SIGNUP_ENABLED", "true"),
        ("PYBALL_CORE_SIGNUP_TOKEN", TOKEN),
    ])
}

/// Claim player `n` from a browser that opened the link; the cookie of its claim.
fn claim(core: &Core, n: u32) -> String {
    let (reply, cookie) = try_claim(core, n, LINK);
    assert_eq!(reply.status, 200, "{reply:?}");
    cookie.expect("a claim sets its cookie")
}

/// Ask to claim player `n` from a browser holding `cookie`.
fn try_claim(core: &Core, n: u32, cookie: &str) -> (Reply, Option<String>) {
    let body = json!({ "player_id": player(n) });
    core.page_with_cookie("PUT", "/api/signup/claim", cookie, Some(body))
}

/// Join (`PUT`) or leave (`DELETE`) `meetup` with the claim `cookie`.
fn sign(core: &Core, method: &str, meetup: &Value, cookie: &str) -> Reply {
    let path = format!("/api/signup/meetups/{}", meetup["id"].as_str().unwrap());
    core.page_with_cookie(method, &path, cookie, None).0
}

/// What the page shows a browser holding `cookie`.
fn show(core: &Core, cookie: &str) -> Reply {
    core.page_with_cookie("GET", "/api/signup", cookie, None).0
}

#[test]
fn everything_is_a_404_while_the_page_is_off() {
    let core = Core::start_with_env(&[("PYBALL_CORE_SIGNUP_TOKEN", TOKEN)]);
    core.write_data(
        "signup_claims.json",
        &json!([{ "player_id": player(1), "claimed_at": "2026-12-01T10:00:00", "token": "c" }]),
    );
    for cookie in [LINK, "pyball_signup_claim=c"] {
        assert_error(&show(&core, cookie), 404, "not_found", json!({}));
        let reply = try_claim(&core, 2, cookie).0;
        assert_error(&reply, 404, "not_found", json!({}));
    }
    let url = core
        .api_url()
        .replace("/api/v1", "/signup?token=signup-0123456789-0123456789-012");
    let page = reqwest::blocking::get(url).unwrap();
    assert_eq!(page.status(), 404);
    assert!(page.text().unwrap().contains("turned off right now"));
}

#[test]
fn only_the_link_or_a_claim_opens_the_page() {
    let core = start();
    for cookie in [
        "",
        "pyball_signup_token=old",
        "pyball_signup_claim=nope",
        "pyball_signup_claim=",
    ] {
        assert_error(&show(&core, cookie), 401, "unauthorized", json!({}));
        let reply = try_claim(&core, 1, cookie).0;
        assert_error(&reply, 401, "unauthorized", json!({}));
    }
    assert_eq!(show(&core, LINK).status, 200);
    let settings = core.page_with_cookie("GET", "/api/signup/settings", LINK, None);
    assert_eq!(settings.0.json["locale"], "en_US.UTF-8");

    // The link of the page opens nothing else.
    for path in ["/api/players", "/api/settings"] {
        let request = core.page_request("GET", path).header("cookie", LINK);
        assert_eq!(request.send().unwrap().status(), 401, "{path}");
    }
}

/// Open `path` with `cookie`: the status, where it redirects and the cookie it sets.
fn open(core: &Core, path: &str, cookie: &str) -> (u16, String, String) {
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let url = format!("{}{path}", core.api_url().trim_end_matches("/api/v1"));
    let request = client.get(url).header("cookie", cookie);
    let response = request.send().unwrap();
    let header = |name: &str| {
        let value = response.headers().get(name);
        value.map_or(String::new(), |v| v.to_str().unwrap().to_owned())
    };
    (
        response.status().as_u16(),
        header("location"),
        header("set-cookie"),
    )
}

#[test]
fn the_link_leaves_its_cookie_and_an_old_one_only_opens_for_a_claim() {
    let core = start();
    let (status, to, cookie) = open(&core, "/signup?token=signup-0123456789-0123456789-012", "");
    assert_eq!((status, to.as_str()), (302, "/signup"));
    assert_eq!(
        cookie,
        format!("{LINK}; HttpOnly; Max-Age=31536000; Path=/; SameSite=lax")
    );
    assert_eq!(open(&core, "/signup", LINK).0, 200);
    for (path, cookie) in [
        ("/signup", ""),
        ("/signup?token=old", ""),
        ("/signup", "pyball_signup_token=old"),
    ] {
        assert_eq!(open(&core, path, cookie).0, 401, "{path} {cookie}");
    }
    let mine = claim(&core, 1);
    let (status, _, renewed) = open(&core, "/signup?token=old", &mine);
    assert_eq!(status, 200);
    assert!(renewed.starts_with(&mine), "{renewed}");

    let off = Core::start_with_env(&[("PYBALL_CORE_SIGNUP_TOKEN", TOKEN)]);
    for path in ["/signup", "/signup?token=signup-0123456789-0123456789-012"] {
        assert_eq!(open(&off, path, LINK).0, 404, "{path}");
    }
}

#[test]
fn the_startup_log_has_the_link_only_while_the_page_is_on() {
    let off = Core::start_with_env(&[("PYBALL_CORE_SIGNUP_TOKEN", TOKEN)]);
    for (core, shown) in [(start(), true), (off, false)] {
        let log = std::fs::read_to_string(core.workspace_path("core.log")).unwrap();
        assert!(log.contains("Manage url: "), "{log}");
        let link = "Signup url: http://localhost/signup?token=signup-0123456789-0123456789-012";
        assert_eq!(log.contains(link), shown, "{log}");
    }
}

#[test]
fn a_claimed_name_is_out_of_reach_of_another_browser() {
    let core = start();
    core.create_meetup("2026-12-02T20:00:00");
    let before = show(&core, LINK).json;
    assert_eq!(
        (&before["player"], &before["meetup"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(before["names"].as_array().unwrap().len(), 14);

    let mine = claim(&core, 1);
    let names = show(&core, LINK).json["names"].clone();
    assert_eq!(
        names[0],
        json!({ "id": player(1), "name": "Álvaro", "claimed": true })
    );
    assert_eq!(names[1]["claimed"], false);
    let refused = try_claim(&core, 1, LINK).0;
    assert_error(
        &refused,
        409,
        "signup_name_claimed",
        json!({ "name": "Álvaro" }),
    );
    let released = core.page_with_cookie("DELETE", "/api/signup/claim", LINK, None);
    assert_error(&released.0, 409, "signup_name_not_claimed", json!({}));
    let second = try_claim(&core, 2, &mine).0;
    assert_error(&second, 409, "signup_has_name", json!({}));
    assert_eq!(show(&core, &mine).json["player"]["name"], "Álvaro");
}

#[test]
fn a_browser_releases_its_name_and_picks_another() {
    let core = start();
    let mine = claim(&core, 1);
    let (reply, link) = core.page_with_cookie("DELETE", "/api/signup/claim", &mine, None);
    assert_eq!(reply.json["names"][0]["claimed"], false);
    assert_eq!(link.as_deref(), Some(LINK));
    assert_error(&show(&core, &mine), 401, "unauthorized", json!({}));
    assert_eq!(try_claim(&core, 2, &link.unwrap()).0.status, 200);
}

#[test]
fn a_player_joins_and_leaves_and_the_events_tell() {
    let core = start();
    let meetup = core.create_meetup("2026-12-02T20:00:00");
    let mine = claim(&core, 1);
    let shown = show(&core, &mine).json["meetup"].clone();
    assert_eq!(
        (&shown["joined"], &shown["count"]),
        (&json!(false), &json!(0))
    );

    let joined = sign(&core, "PUT", &meetup, &mine);
    assert_eq!(joined.json["meetup"]["joined"], true, "{joined:?}");
    assert_eq!(joined.json["meetup"]["names"], json!(["Álvaro"]));
    assert_eq!(
        sign(&core, "PUT", &meetup, &mine).status,
        200,
        "joining twice"
    );
    let left = sign(&core, "DELETE", &meetup, &mine);
    assert_eq!(left.json["meetup"]["joined"], false);
    let again = sign(&core, "DELETE", &meetup, &mine);
    assert_eq!(
        (again.status, &again.json["code"]),
        (409, &json!("player_not_in_meetup"))
    );

    let kinds: Vec<Value> = core.event_log().iter().map(|e| e["type"].clone()).collect();
    assert_eq!(kinds, ["meetup.created", "player.joined", "player.left"]);
    assert_eq!(core.event_log()[1]["player"]["id"], player(1));
}

#[test]
fn a_substitute_joins_only_during_a_search_and_sees_only_substitutes() {
    let core = start();
    let meetup = core.create_meetup("2026-12-02T20:00:00");
    let (regular, substitute) = (claim(&core, 1), claim(&core, 13));
    sign(&core, "PUT", &meetup, &regular);
    let refused = sign(&core, "PUT", &meetup, &substitute);
    assert_error(&refused, 409, "substitute_search_closed", json!({}));

    let search = "/api/meetups/2026-12-02T20:00/substitute-search";
    core.page("PUT", search, None);
    let joined = sign(&core, "PUT", &meetup, &substitute).json["meetup"].clone();
    let names = joined["names"].as_array().unwrap();
    assert_eq!((&joined["count"], names.len()), (&json!(2), 1));
    let seen = show(&core, &regular).json["meetup"].clone();
    assert_eq!(seen["names"], json!(["Álvaro", names[0]]));

    core.page("DELETE", search, None);
    let left = sign(&core, "DELETE", &meetup, &substitute);
    assert_eq!(left.status, 200, "a substitute leaves with no search open");
}

#[test]
fn signup_ends_with_the_teams_and_follows_the_active_meetup() {
    let core = start();
    let mine = claim(&core, 1);
    assert_eq!(show(&core, &mine).json["meetup"], Value::Null);
    let open = crate::harness::open_meetup(2, false);
    core.write_data("meetups/20261202T2000.json", &open);
    assert_eq!(
        show(&core, &mine).json["meetup"]["refusal"],
        "signup_closed"
    );
    let left = sign(&core, "DELETE", &open, &mine);
    assert_error(&left, 409, "signup_closed", json!({}));

    core.create_meetup("2026-12-09T20:00:00");
    let stale = sign(&core, "PUT", &open, &mine);
    assert_error(&stale, 409, "signup_meetup_changed", json!({}));
}

#[test]
fn a_deleted_player_s_claim_opens_nothing() {
    let core = start();
    let mine = claim(&core, 1);
    core.page("DELETE", &format!("/api/players/{}", player(1)), None);
    assert_error(&show(&core, &mine), 401, "unauthorized", json!({}));
}

#[test]
fn the_manager_turns_the_page_on_and_replaces_its_link_keeping_the_claims() {
    let core = Core::start();
    let page = core.page("GET", "/api/signup-page", None).json;
    assert_eq!(
        (&page["enabled"], &page["url"]),
        (&json!(false), &Value::Null)
    );
    let turn = |on: bool| core.page("PUT", "/api/signup-page", Some(json!({ "enabled": on })));
    let url = turn(true).json["url"].as_str().unwrap().to_owned();
    let cookie = |url: &str| {
        format!(
            "pyball_signup_token={}",
            url.split_once("token=").unwrap().1
        )
    };
    let opens = |cookie: &str| open(&core, "/signup", cookie).0;
    // The reload swaps servers, so a request may fail in between.
    let reached = |cookie: &str, status: u16| {
        let client = reqwest::blocking::Client::new();
        let url = format!("{}/signup", core.api_url().trim_end_matches("/api/v1"));
        wait_until("the reload", 20, || {
            let reply = client.get(&url).header("cookie", cookie).send();
            reply.is_ok_and(|r| r.status().as_u16() == status)
        });
    };
    reached(&cookie(&url), 200);
    let mine = try_claim(&core, 1, &cookie(&url)).1.unwrap();

    let renewed = core.page("POST", "/api/signup-page/link", None).json;
    assert_eq!(renewed["claims"][0]["name"], "Álvaro");
    let new = renewed["url"].as_str().unwrap().to_owned();
    assert_ne!(new, url);
    reached(&cookie(&new), 200);
    assert_eq!((opens(&cookie(&url)), opens(&mine)), (401, 200));

    turn(false);
    reached(&mine, 404);
    assert_eq!(turn(true).json["url"], new, "off and on keeps the link");
    reached(&mine, 200);
}

#[test]
fn the_manager_frees_a_name_for_the_real_player() {
    let core = start();
    let thief = claim(&core, 1);
    let path = format!("/api/signup-page/claims/{}", player(1));
    assert_eq!(core.page("DELETE", &path, None).json["claims"], json!([]));
    assert_error(&show(&core, &thief), 401, "unauthorized", json!({}));
    claim(&core, 1);

    let request = core.page_request("DELETE", &path).header("cookie", LINK);
    assert_eq!(request.send().unwrap().status(), 401, "only the manager");
    let pinned = core.page("PUT", "/api/signup-page", Some(json!({ "enabled": false })));
    assert_error(
        &pinned,
        422,
        "pinned_key",
        json!({ "key": "signup_enabled" }),
    );
}
