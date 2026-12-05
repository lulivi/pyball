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

//! telegram against PyBall's committed plugin contract, `plugins/openapi.json`.
//!
//! For each call the plugin makes, the response schema becomes sample JSON that its own
//! types must decode, and every field they read must be in it. A renamed field, a changed
//! type or a field that became nullable fails here once the schema is regenerated.

use pyball_client::contract::operation;
use serde_json::Value;

use crate::api::{ACTIVE, EVENTS, JOIN, LEAVE, MEETUPS, STATS, check_endpoints};

const SCHEMA: &str = include_str!("../../openapi.json");

fn schema() -> Value {
    serde_json::from_str(SCHEMA).unwrap()
}

#[test]
fn every_call_the_plugin_makes_matches_the_schema() {
    check_endpoints(&schema());
}

#[test]
fn the_client_calls_pyball_only_through_its_endpoints() {
    // A path written anywhere but the endpoints! table would go unchecked.
    let sources = [
        ("bot.rs", include_str!("bot.rs")),
        ("callbacks.rs", include_str!("callbacks.rs")),
        ("callups.rs", include_str!("callups.rs")),
        ("commands.rs", include_str!("commands.rs")),
        ("dates.rs", include_str!("dates.rs")),
        ("formatters.rs", include_str!("formatters.rs")),
    ];
    for (name, source) in sources {
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(
            !code.contains("\"/"),
            "{name} builds a PyBall path outside endpoints!"
        );
    }
}

#[test]
fn the_plugin_can_resume_the_event_stream() {
    let schema = schema();
    let params = operation(&schema, &EVENTS)["parameters"]
        .as_array()
        .unwrap();
    assert!(
        params
            .iter()
            .any(|p| p["in"] == "header" && p["name"] == "last-event-id"),
        "GET /events no longer reads the Last-Event-ID header"
    );
}

#[test]
fn the_query_parameters_the_plugin_sends_exist() {
    let schema = schema();
    for (op, name) in [
        (operation(&schema, &MEETUPS), "date"),
        (operation(&schema, &STATS), "scope"),
    ] {
        let params = op["parameters"].as_array().unwrap();
        assert!(
            params
                .iter()
                .any(|p| p["in"] == "query" && p["name"] == name),
            "the query parameter `{name}` is gone"
        );
    }
}

#[test]
fn joining_and_leaving_take_the_meetup_and_player_in_the_path() {
    let schema = schema();
    for op in [operation(&schema, &JOIN), operation(&schema, &LEAVE)] {
        let params = op["parameters"].as_array().unwrap();
        for name in ["meetup_id", "player_id"] {
            assert!(
                params
                    .iter()
                    .any(|p| p["in"] == "path" && p["name"] == name)
            );
        }
    }
}

#[test]
fn no_active_meetup_is_a_404() {
    let schema = schema();
    assert!(
        operation(&schema, &ACTIVE)["responses"]
            .get("404")
            .is_some(),
        "GET /meetups/active no longer answers 404 when there is no active meetup"
    );
}
