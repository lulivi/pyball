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

//! The `core` area, what a core serves before any player or meetup: its settings, to plugins
//! and to the pages, its bearer check, `openapi.json`, and the event stream over an
//! `events.jsonl` it was given.

use crate::harness::Core;
use serde_json::{Value, json};

#[test]
fn the_settings_are_the_club_display_ones() {
    let core = Core::start();
    let reply = core.call("GET", "/settings", &[], None);
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.json,
        json!({
            "display_date_format": "%Y-%m-%d %H:%M",
            "locale": "en_US.UTF-8",
            "location": "Campo",
            "default_hour": "20:00",
        })
    );
}

#[test]
fn the_pages_read_the_same_settings() {
    let core = Core::start();
    let reply = core.page("GET", "/api/settings", None);
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.json,
        json!({
            "display_date_format": "%Y-%m-%d %H:%M",
            "locale": "en_US.UTF-8",
            "location": "Campo",
            "default_hour": "20:00",
            "languages": ["en", "es", "es_AR", "es_ES"],
        })
    );
}

#[test]
fn a_club_table_is_laid_over_the_built_in_one_of_its_name() {
    let core = Core::start();
    let get = |name: &str| {
        core.page_request("GET", &format!("/lang/{name}.json"))
            .send()
            .unwrap()
    };
    let table = |name: &str| get(name).json::<serde_json::Value>().unwrap();
    let (built_in, es, es_ar) = (table("en"), table("es"), table("es_AR"));
    assert_eq!(built_in["common.cancel"], "Cancel");
    assert_eq!(es["common.cancel"], "Anular");
    assert_eq!(es["callup.title"], "Convocatoria");
    assert_eq!(es_ar, json!({ "common.cancel": "Cancelá" }));
    assert_eq!(get("fr").status(), 404);
}

#[test]
fn a_missing_or_wrong_token_is_refused() {
    let core = Core::start();
    core.assert_unauthorized("GET", "/settings", None);
    core.assert_unauthorized("GET", "/settings", Some("wrong"));
    core.assert_unauthorized("GET", "/events?after=-1", None);
}

#[test]
fn openapi_json_is_the_committed_contract_without_a_token() {
    let core = Core::start();
    let response = core.request("GET", "/openapi.json", None).send().unwrap();
    assert_eq!(response.status(), 200);
    let mut committed: Value =
        serde_json::from_str(include_str!("../../../plugins/openapi.json")).unwrap();
    // Served, the schema names its base path, so a client generated from it needs no other.
    committed["servers"] = json!([{ "url": "/api/v1" }]);
    assert_eq!(response.json::<Value>().unwrap(), committed);
}

#[test]
fn the_stream_replays_and_resumes_a_given_log() {
    let core = Core::start_with_events(&log(&[1, 2]));
    let given = core.event_log();
    let mut stream = core.events("/events?after=0", None);
    assert_eq!([stream.next_event(), stream.next_event()], given[..]);
    assert_eq!(core.events("/events?after=1", None).next_event(), given[1]);
    assert_eq!(core.events("/events", Some(1)).next_event(), given[1]);
}

#[test]
fn the_stream_rejects_a_negative_position() {
    let core = Core::start_with_events(&log(&[1]));
    assert_eq!(core.call("GET", "/events?after=-1", &[], None).status, 422);
}

#[test]
fn a_last_line_torn_by_a_crash_is_dropped() {
    let core = Core::start_with_events(&format!("{}{{\"id\": 3, \"ty", log(&[1, 2])));
    assert_eq!(core.event_log().len(), 2);
    let mut stream = core.events("/events?after=1", None);
    assert_eq!(stream.next_event()["id"], 2);
}

/// One `events.jsonl` line per id: a `meetup.created` of a meetup with no players.
fn log(ids: &[u64]) -> String {
    ids.iter()
        .map(|id| {
            let event = json!({
                "id": id,
                "type": "meetup.created",
                "occurred_at": "2026-11-20T10:00:00.000000+01:00",
                "meetup": {
                    "id": "20000000-0000-4000-8000-000000000001",
                    "date": "2026-12-02T20:00:00",
                    "location": "Campo",
                    "capacity": 10,
                    "substitute_search": false,
                    "players": [],
                    "teams": null,
                    "matches": [],
                    "closed": false,
                },
            });
            format!("{event}\n")
        })
        .collect()
}
