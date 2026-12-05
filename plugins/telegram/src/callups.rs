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

//! The callup messages in the regulars and substitutes chats, kept in step with PyBall.
//!
//! Each event from PyBall's stream sends, edits or cancels them. A Telegram error is logged
//! and the event counts as handled: a message that cannot be edited stays as it was. A
//! PyBall error propagates, so the plugin restarts and handles the event again.

use std::collections::HashMap;
use std::sync::Mutex;

use anyhow::Result;
use pyball_client::Api;
use serde_json::Value;

use crate::api::{Event, Meetup, PLAYERS, STATS, SUMMARY};
use crate::bot::Bot;
use crate::config::{Chat, Config};
use crate::formatters::{Formatter, escape_summary};
use crate::state::{ChatType, MessageStore, TrackedMessage};

/// The plugin's context: posts and updates the callups of each meetup, and the stats after
/// a match.
pub struct Callups {
    /// The Telegram bot.
    pub bot: Bot,
    /// PyBall's plugin API.
    pub api: Api,
    /// The plugin's settings.
    pub config: Config,
    /// The club's messages and dates.
    pub fmt: Formatter,
    /// Held while an event or a Telegram update is handled, so the two threads never
    /// change the state files at once.
    pub turn: Mutex<()>,
}

impl Callups {
    /// The context of the plugin.
    pub fn new(bot: Bot, api: Api, config: Config, fmt: Formatter) -> Self {
        Self {
            bot,
            api,
            config,
            fmt,
            turn: Mutex::new(()),
        }
    }

    /// The store of tracked messages.
    pub fn messages(&self) -> MessageStore {
        MessageStore::new(self.config.messages_file())
    }

    /// Bring the callups up to date with `event`.
    pub fn handle(&self, event: &Event) -> Result<()> {
        let meetup = &event.meetup;
        match (event.kind.as_str(), &event.previous_date) {
            ("meetup.created", _) => self.send_regulars(meetup),
            ("meetup.date_changed", Some(previous)) => {
                self.messages().rename_date(previous, &meetup.date)?;
                self.refresh(meetup, meetup.signup_open(), "")
            }
            ("meetup.cancelled", _) => {
                self.refresh(meetup, false, &self.fmt.t("cancelled", &[]))?;
                self.untrack(meetup)
            }
            ("match.closed" | "meetup.closed", _) => {
                self.refresh(meetup, false, "")?;
                self.untrack(meetup)?;
                self.post_stats()
            }
            ("match.edited", _) => self.announce_correction(meetup),
            ("substitute_search.opened", _) if self.config.substitutes_meetups.is_set() => {
                self.send_substitutes(meetup)
            }
            ("player.joined" | "player.left", _) => self.refresh(meetup, true, ""),
            _ => self.refresh(meetup, meetup.signup_open(), ""),
        }
    }

    /// Post a new regulars callup for `meetup` and track it.
    pub fn send_regulars(&self, meetup: &Meetup) -> Result<()> {
        let (names, _) = self.players()?;
        let text = self
            .fmt
            .main_message(meetup, &names, &self.summary(meetup)?);
        let keyboard = meetup
            .signup_open()
            .then(|| self.fmt.main_keyboard(&meetup.date));
        self.send(
            meetup,
            ChatType::Regular,
            self.config.regulars_meetups,
            &text,
            keyboard,
        )
    }

    /// Post a new substitutes callup for `meetup` and track it.
    ///
    /// The buttons are attached only while the substitute search is open.
    pub fn send_substitutes(&self, meetup: &Meetup) -> Result<()> {
        let (names, groups) = self.players()?;
        let text = self.fmt.subs_message(meetup, &names, &groups);
        let keyboard = meetup
            .substitute_search
            .then(|| self.fmt.subs_keyboard(&meetup.date));
        self.send(
            meetup,
            ChatType::Substitute,
            self.config.substitutes_meetups,
            &text,
            keyboard,
        )
    }

    /// Edit the tracked callups of `meetup` to show it as it is now, with the buttons if
    /// `keyboard`, after `prefix`.
    pub fn refresh(&self, meetup: &Meetup, keyboard: bool, prefix: &str) -> Result<()> {
        let store = self.messages();
        let regular = store.get(&meetup.date, ChatType::Regular)?;
        let substitute = store.get(&meetup.date, ChatType::Substitute)?;
        if regular.is_none() && substitute.is_none() {
            return Ok(());
        }
        let (names, groups) = self.players()?;
        if let Some(message) = regular {
            let text = self
                .fmt
                .main_message(meetup, &names, &self.summary(meetup)?);
            let markup = keyboard.then(|| self.fmt.main_keyboard(&meetup.date));
            self.edit(message, &format!("{prefix}{text}"), markup);
        }
        if let Some(message) = substitute {
            let text = self.fmt.subs_message(meetup, &names, &groups);
            let markup = (keyboard && meetup.substitute_search)
                .then(|| self.fmt.subs_keyboard(&meetup.date));
            self.edit(message, &format!("{prefix}{text}"), markup);
        }
        Ok(())
    }

    /// Post the season stats image to the stats chat, if one is configured.
    pub fn post_stats(&self) -> Result<()> {
        let chat = self.config.regulars_stats;
        if !chat.is_set() {
            return Ok(());
        }
        let png = self.api.call_bytes(&STATS, &[("scope", "season")])?;
        let caption = self.fmt.t("stats_caption", &[]);
        if let Err(error) = self
            .bot
            .send_photo(chat.chat_id, chat.thread_id, &png, &caption)
        {
            eprintln!("error: Could not post the stats: {error:#}");
        }
        Ok(())
    }

    /// The names and the groups of every player, by id.
    pub fn players(&self) -> Result<(HashMap<String, String>, HashMap<String, String>)> {
        let players = self.api.call(&PLAYERS, "")?;
        let names = players
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        let groups = players.into_iter().map(|p| (p.id, p.group)).collect();
        Ok((names, groups))
    }

    /// Post a corrected result as a new message: the old callups are no longer tracked.
    fn announce_correction(&self, meetup: &Meetup) -> Result<()> {
        let chat = self.config.regulars_meetups;
        let corrected = self.fmt.t("result_corrected", &[]);
        let text = format!("{corrected}\n\n{}", escape_summary(&self.summary(meetup)?));
        if let Err(error) = self
            .bot
            .send_message(chat.chat_id, chat.thread_id, &text, None)
        {
            eprintln!("error: Could not post the corrected result: {error:#}");
            return Ok(());
        }
        self.post_stats()
    }

    /// Send a callup and track it; a Telegram error is logged.
    fn send(
        &self,
        meetup: &Meetup,
        kind: ChatType,
        chat: Chat,
        text: &str,
        keyboard: Option<Value>,
    ) -> Result<()> {
        match self
            .bot
            .send_message(chat.chat_id, chat.thread_id, text, keyboard)
        {
            Ok(message_id) => {
                let tracked = TrackedMessage {
                    chat_id: chat.chat_id,
                    thread_id: chat.thread_id,
                    message_id,
                };
                self.messages().save(&meetup.date, kind, tracked)
            }
            Err(error) => {
                eprintln!("error: Could not post the {kind:?} callup: {error:#}");
                Ok(())
            }
        }
    }

    /// Edit a tracked message; a Telegram error is logged.
    fn edit(&self, message: TrackedMessage, text: &str, keyboard: Option<Value>) {
        if let Err(error) =
            self.bot
                .edit_message_text(message.chat_id, message.message_id, text, keyboard)
        {
            eprintln!(
                "warning: Could not edit message {}: {error:#}",
                message.message_id
            );
        }
    }

    /// Stop tracking the callups of `meetup`.
    fn untrack(&self, meetup: &Meetup) -> Result<()> {
        let store = self.messages();
        store.delete(&meetup.date, ChatType::Regular)?;
        store.delete(&meetup.date, ChatType::Substitute)
    }

    /// The result summary of a closed meetup, empty for an open one.
    fn summary(&self, meetup: &Meetup) -> Result<String> {
        if !meetup.closed {
            return Ok(String::new());
        }
        Ok(self.api.call(&SUMMARY, &meetup.id)?.text)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::{DATE, Harness, LUIS, meetup, meetup_with};

    fn event(kind: &str, meetup: Value, extra: Value) -> Event {
        let mut event = json!({ "id": 1, "type": kind, "meetup": meetup });
        for (key, value) in extra.as_object().into_iter().flatten() {
            event[key] = value.clone();
        }
        serde_json::from_value(event).unwrap()
    }

    fn tracked(chat_id: i64, message_id: i64) -> TrackedMessage {
        TrackedMessage {
            chat_id,
            thread_id: None,
            message_id,
        }
    }

    #[test]
    fn a_new_meetup_posts_the_regulars_callup_with_buttons() {
        let h = Harness::new();
        h.callups
            .handle(&event("meetup.created", meetup(), json!({})))
            .unwrap();

        let sent = h.telegram.calls("sendMessage")[0].json();
        assert_eq!(
            (sent["chat_id"].as_i64(), sent["message_thread_id"].as_i64()),
            (Some(-10), Some(5))
        );
        let buttons = &sent["reply_markup"]["inline_keyboard"][0];
        assert_eq!(buttons[0]["callback_data"], "join:2026-11-25T20:00");
        let message = h.callups.messages().get(DATE, ChatType::Regular).unwrap();
        assert_eq!(
            message,
            Some(TrackedMessage {
                chat_id: -10,
                thread_id: Some(5),
                message_id: 100
            })
        );
    }

    #[test]
    fn a_join_edits_both_callups_with_the_subs_buttons_only_while_searching() {
        let h = Harness::new();
        let store = h.callups.messages();
        store
            .save(DATE, ChatType::Regular, tracked(-10, 1))
            .unwrap();
        store
            .save(DATE, ChatType::Substitute, tracked(-20, 2))
            .unwrap();

        h.callups
            .handle(&event("player.joined", meetup(), json!({})))
            .unwrap();

        let edits = h.telegram.calls("editMessageText");
        assert_eq!(edits[0].json()["message_id"], 1);
        assert!(edits[0].json().get("reply_markup").is_some());
        assert_eq!(edits[1].json()["message_id"], 2);
        assert!(edits[1].json().get("reply_markup").is_none());
    }

    #[test]
    fn a_closed_meetup_shows_the_summary_untracks_and_posts_stats() {
        for kind in ["match.closed", "meetup.closed"] {
            let h = Harness::new();
            h.core.route(
                "GET",
                "/meetups/m1/summary",
                json!({ "text": "*White - 1*" }),
            );
            h.core
                .bytes("GET", "/stats.png?scope=season", b"png".to_vec());
            h.callups
                .messages()
                .save(DATE, ChatType::Regular, tracked(-10, 1))
                .unwrap();

            h.callups
                .handle(&event(
                    kind,
                    meetup_with(json!({ "closed": true })),
                    json!({}),
                ))
                .unwrap();

            let edit = h.telegram.calls("editMessageText")[0].json();
            assert_eq!(edit["text"], "*White \\- 1*");
            assert!(edit.get("reply_markup").is_none());
            assert_eq!(
                h.callups.messages().get(DATE, ChatType::Regular).unwrap(),
                None
            );
            let photo = &h.telegram.calls("sendPhoto")[0];
            let body = String::from_utf8_lossy(&photo.body).into_owned();
            for part in [
                "name=\"chat_id\"\r\n\r\n-30",
                "name=\"message_thread_id\"\r\n\r\n7",
                "png",
            ] {
                assert!(body.contains(part), "{kind}: {part}");
            }
            assert!(
                h.core
                    .calls()
                    .contains(&"GET /stats.png?scope=season".to_owned())
            );
        }
    }

    #[test]
    fn a_cancelled_meetup_is_marked_and_forgotten() {
        let h = Harness::new();
        h.callups
            .messages()
            .save(DATE, ChatType::Regular, tracked(-10, 1))
            .unwrap();

        h.callups
            .handle(&event("meetup.cancelled", meetup(), json!({})))
            .unwrap();

        let edit = h.telegram.calls("editMessageText")[0].json();
        assert!(
            edit["text"]
                .as_str()
                .unwrap()
                .starts_with("🚫 *CANCELADO*\n\n📅")
        );
        assert!(edit.get("reply_markup").is_none());
        assert_eq!(
            h.callups.messages().get(DATE, ChatType::Regular).unwrap(),
            None
        );
    }

    #[test]
    fn a_new_date_moves_the_tracking() {
        let h = Harness::new();
        h.callups
            .messages()
            .save(DATE, ChatType::Regular, tracked(-10, 1))
            .unwrap();
        let later = "2026-11-26T21:00:00";

        let moved = event(
            "meetup.date_changed",
            meetup_with(json!({ "date": later })),
            json!({ "previous_date": DATE }),
        );
        h.callups.handle(&moved).unwrap();

        assert_eq!(
            h.callups.messages().get(later, ChatType::Regular).unwrap(),
            Some(tracked(-10, 1))
        );
        let edit = h.telegram.calls("editMessageText")[0].json();
        assert!(edit["text"].as_str().unwrap().contains("2026-11-26 21:00"));
    }

    #[test]
    fn an_opened_search_posts_the_substitutes_callup() {
        let h = Harness::new();
        let opened = event(
            "substitute_search.opened",
            meetup_with(json!({ "substitute_search": true })),
            json!({}),
        );
        h.callups.handle(&opened).unwrap();

        let sent = h.telegram.calls("sendMessage")[0].json();
        assert_eq!(sent["chat_id"], -20);
        let data = sent["reply_markup"]["inline_keyboard"][0][0]["callback_data"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(data.starts_with("join_sub:"));
        assert_eq!(
            h.callups
                .messages()
                .get(DATE, ChatType::Substitute)
                .unwrap(),
            Some(tracked(-20, 100))
        );
    }

    #[test]
    fn a_corrected_result_is_a_new_message_and_new_stats() {
        let h = Harness::new();
        h.core
            .route("GET", "/meetups/m1/summary", json!({ "text": "Ana" }));
        h.core
            .bytes("GET", "/stats.png?scope=season", b"png".to_vec());

        h.callups
            .handle(&event(
                "match.edited",
                meetup_with(json!({ "closed": true })),
                json!({}),
            ))
            .unwrap();

        assert_eq!(
            h.telegram.calls("sendMessage")[0].json()["text"],
            "✏️ Resultado corregido\n\nAna"
        );
        assert_eq!(h.telegram.calls("sendPhoto").len(), 1);
    }

    #[test]
    fn any_other_change_edits_the_callup_with_buttons_while_signup_is_open() {
        let h = Harness::new();
        h.callups
            .messages()
            .save(DATE, ChatType::Regular, tracked(-10, 1))
            .unwrap();
        let team = json!({ "name": "A", "color": "white", "emoji": "⚪", "players": [LUIS] });

        let moved = meetup_with(json!({ "location": "Pista 2" }));
        h.callups
            .handle(&event("meetup.location_changed", moved, json!({})))
            .unwrap();
        let teams = meetup_with(json!({ "teams": [team, team] }));
        h.callups
            .handle(&event("teams.set", teams, json!({})))
            .unwrap();

        let edits = h.telegram.calls("editMessageText");
        assert!(edits[0].json().get("reply_markup").is_some());
        assert!(edits[1].json().get("reply_markup").is_none());
    }

    #[test]
    fn untracked_meetups_ask_nothing() {
        let h = Harness::new();
        h.callups
            .handle(&event("meetup.roster_replaced", meetup(), json!({})))
            .unwrap();
        assert!(h.telegram.calls("editMessageText").is_empty());
        assert!(h.core.calls().is_empty());
    }

    #[test]
    fn a_telegram_error_is_logged_and_a_pyball_error_is_not() {
        let h = Harness::new();
        h.telegram.reply(
            "sendMessage",
            400,
            json!({ "ok": false, "description": "no" }),
        );
        h.callups
            .handle(&event("meetup.created", meetup(), json!({})))
            .unwrap();
        assert_eq!(
            h.callups.messages().get(DATE, ChatType::Regular).unwrap(),
            None
        );

        h.callups
            .messages()
            .save(DATE, ChatType::Regular, tracked(-10, 1))
            .unwrap();
        let closed = meetup_with(json!({ "closed": true })); // its summary is not on the core
        assert!(
            h.callups
                .handle(&event("match.closed", closed, json!({})))
                .is_err()
        );
    }
}
