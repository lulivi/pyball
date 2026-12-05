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

//! The join/leave buttons of the callups.
//!
//! A press joins or leaves through the plugin API; the event PyBall records for it then
//! refreshes the callups, like any other change.

use anyhow::Result;

use crate::api::{JOIN, LEAVE, MEETUPS, Meetup, PLAYERS};
use crate::bot::CallbackQuery;
use crate::callups::Callups;
use crate::dates;
use crate::formatters::parse_callback_data;
use crate::state::LinkStore;

/// Join or leave the meetup of the pressed button, as the player linked to the user.
pub fn button_pressed(callups: &Callups, query: &CallbackQuery) -> Result<()> {
    if query.message.is_none() {
        return Ok(());
    }
    let alert = |key: &str| {
        callups
            .bot
            .answer_callback_query(&query.id, Some(&callups.fmt.t(key, &[])))
    };
    let Some((action, stamp)) = parse_callback_data(query.data.as_deref().unwrap_or_default())
    else {
        return alert("cb_invalid_action");
    };
    let Some(date) = dates::from_stamp(stamp) else {
        return alert("cb_invalid_date");
    };
    let found = callups.api.call_params(&MEETUPS, &[], &[("date", &date)])?;
    let Some(meetup) = found.first() else {
        return alert("cb_no_meetup");
    };
    join_or_leave(callups, action, meetup, query)
}

/// Apply `action` (`join`, `leave`, `join_sub` or `leave_sub`), or say why it cannot be.
fn join_or_leave(
    callups: &Callups,
    action: &str,
    meetup: &Meetup,
    query: &CallbackQuery,
) -> Result<()> {
    let alert = |key: &str| {
        callups
            .bot
            .answer_callback_query(&query.id, Some(&callups.fmt.t(key, &[])))
    };
    if !meetup.signup_open() {
        return alert("cb_teams_made");
    }
    let linked = LinkStore::new(callups.config.mapping_file()).player_id(query.from.id)?;
    let Some(player_id) = linked.filter(|id| !id.is_empty()) else {
        return alert("cb_no_player");
    };
    if !is_uuid(&player_id) {
        return alert("cb_bad_link");
    }
    if !callups
        .api
        .call(&PLAYERS, "")?
        .iter()
        .any(|p| p.id == player_id)
    {
        return alert("cb_player_missing");
    }

    let joining = action.starts_with("join");
    let signed_up = meetup.players.contains(&player_id);
    if joining && signed_up {
        return alert("cb_already_in");
    }
    if !joining && !signed_up {
        return alert("cb_not_in");
    }
    if action == "join_sub" && !meetup.substitute_search {
        return alert("cb_subs_closed");
    }

    let endpoint = if joining { &JOIN } else { &LEAVE };
    let vars = [
        ("meetup_id", meetup.id.as_str()),
        ("player_id", player_id.as_str()),
    ];
    if let Err(error) = callups.api.call_params(endpoint, &vars, &[]) {
        eprintln!("error: Could not {action} player {player_id}: {error:#}");
        return Ok(());
    }
    callups.bot.answer_callback_query(&query.id, None)
}

/// Whether `value` is a UUID, written with or without its dashes.
fn is_uuid(value: &str) -> bool {
    let hex: String = value.split('-').collect();
    let dashes = value.len() - hex.len();
    hex.len() == 32 && hex.bytes().all(|b| b.is_ascii_hexdigit()) && (dashes == 0 || dashes == 4)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::bot::{CallbackQuery, ChatRef, Message, User};
    use crate::testing::{Harness, LUIS, SUB, meetup, meetup_with};

    fn press(data: &str) -> CallbackQuery {
        CallbackQuery {
            id: "q1".into(),
            from: User { id: 7 },
            data: Some(data.into()),
            message: Some(Message {
                message_id: 1,
                chat: ChatRef { id: -10 },
                from: None,
                text: None,
                message_thread_id: None,
                is_topic_message: false,
            }),
        }
    }

    fn found(h: &Harness) {
        h.core.route(
            "GET",
            "/meetups?date=2026-11-25T20%3A00%3A00",
            json!([meetup()]),
        );
    }

    #[test]
    fn a_linked_player_joins_through_the_api() {
        let h = Harness::new();
        found(&h);
        LinkStore::new(h.callups.config.mapping_file())
            .link(7, SUB)
            .unwrap();
        h.core.route(
            "PUT",
            &format!("/meetups/m1/players/{SUB}"),
            meetup_with(json!({ "players": [LUIS, SUB] })),
        );

        button_pressed(&h.callups, &press("join:2026-11-25T20:00")).unwrap();

        let calls = h.core.calls();
        assert!(calls.contains(&"GET /meetups?date=2026-11-25T20%3A00%3A00".to_owned()));
        assert!(calls.contains(&format!("PUT /meetups/m1/players/{SUB}")));
        assert_eq!(
            h.telegram.calls("answerCallbackQuery")[0].json(),
            json!({ "callback_query_id": "q1" })
        );
    }

    #[test]
    fn refusals_explain_themselves() {
        for (data, linked, reply) in [
            (
                "join:2026-11-25T20:00",
                None,
                "No tienes ningún jugador vinculado",
            ),
            ("join:2026-11-25T20:00", Some(LUIS), "Ya estás unido"),
            (
                "leave:2026-11-25T20:00",
                Some(SUB),
                "No estás en este meetup",
            ),
            (
                "join_sub:2026-11-25T20:00",
                Some(SUB),
                "búsqueda de suplentes está cerrada",
            ),
            (
                "join:2026-11-25T20:00",
                Some("not-a-uuid"),
                "Vinculación de jugador no válida",
            ),
            ("dance:2026-11-25T20:00", None, "Datos de acción no válidos"),
            ("join:yesterday", None, "Formato de fecha no válido"),
        ] {
            let h = Harness::new();
            found(&h);
            if let Some(player) = linked {
                LinkStore::new(h.callups.config.mapping_file())
                    .link(7, player)
                    .unwrap();
            }
            button_pressed(&h.callups, &press(data)).unwrap();

            let answer = h.telegram.calls("answerCallbackQuery")[0].json();
            assert!(
                answer["text"].as_str().unwrap().contains(reply),
                "{data}: {answer}"
            );
            assert_eq!(answer["show_alert"], true);
            assert!(
                !h.core.calls().iter().any(|c| c.starts_with("PUT")),
                "{data}"
            );
        }
    }

    #[test]
    fn buttons_of_a_meetup_with_teams_do_nothing() {
        let h = Harness::new();
        let team = json!({ "name": "A", "color": "white", "emoji": "⚪", "players": [LUIS] });
        let with_teams = meetup_with(json!({ "teams": [team, team] }));
        h.core.route(
            "GET",
            "/meetups?date=2026-11-25T20%3A00%3A00",
            json!([with_teams]),
        );
        LinkStore::new(h.callups.config.mapping_file())
            .link(7, LUIS)
            .unwrap();

        button_pressed(&h.callups, &press("leave:2026-11-25T20:00")).unwrap();

        let answer = h.telegram.calls("answerCallbackQuery")[0].json();
        assert!(
            answer["text"]
                .as_str()
                .unwrap()
                .contains("Los equipos ya están hechos")
        );
    }

    #[test]
    fn a_player_who_left_the_club_is_told_so_and_a_failed_join_is_not_answered() {
        let h = Harness::new();
        found(&h);
        LinkStore::new(h.callups.config.mapping_file())
            .link(7, "33333333-3333-4333-8333-333333333333")
            .unwrap();
        button_pressed(&h.callups, &press("join:2026-11-25T20:00")).unwrap();
        assert!(
            h.telegram.calls("answerCallbackQuery")[0].json()["text"]
                .as_str()
                .unwrap()
                .contains("Jugador no encontrado")
        );

        LinkStore::new(h.callups.config.mapping_file())
            .link(8, SUB)
            .unwrap();
        let mut query = press("join:2026-11-25T20:00");
        query.from.id = 8; // the join itself is not on the core: 404
        button_pressed(&h.callups, &query).unwrap();
        assert_eq!(h.telegram.calls("answerCallbackQuery").len(), 1);
    }

    #[test]
    fn uuids_are_written_with_or_without_dashes() {
        assert!(is_uuid(LUIS));
        assert!(is_uuid("11111111111141118111111111111111"));
        assert!(!is_uuid("not-a-uuid"));
        assert!(!is_uuid(""));
    }
}
