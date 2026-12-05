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

//! The Telegram Bot API, over `ureq`: the calls the plugin makes and the updates it reads.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// Where the Bot API is.
pub const API_URL: &str = "https://api.telegram.org";

/// How long Telegram holds a `getUpdates` call open waiting for one, in seconds.
const POLL_SECONDS: u64 = 30;

/// A bot, as the Bot API sees it.
#[derive(Clone)]
pub struct Bot {
    /// The API's base URL, without a trailing slash.
    base: String,
    /// The bot's token.
    token: String,
    /// The HTTP agent every call goes through.
    agent: ureq::Agent,
}

/// Something Telegram sends the bot.
#[derive(Debug, Clone, Deserialize)]
pub struct Update {
    #[allow(clippy::missing_docs_in_private_items)]
    pub update_id: i64,
    /// A message to the bot, such as a command.
    pub message: Option<Message>,
    /// A button pressed.
    pub callback_query: Option<CallbackQuery>,
}

/// A Telegram message, with the fields the plugin reads.
#[derive(Debug, Clone, Deserialize)]
pub struct Message {
    #[allow(clippy::missing_docs_in_private_items)]
    pub message_id: i64,
    #[allow(clippy::missing_docs_in_private_items)]
    pub chat: ChatRef,
    #[allow(clippy::missing_docs_in_private_items)]
    pub from: Option<User>,
    #[allow(clippy::missing_docs_in_private_items)]
    pub text: Option<String>,
    /// The forum topic the message is in, if it is in one.
    #[serde(default)]
    pub message_thread_id: Option<i64>,
    #[allow(clippy::missing_docs_in_private_items)]
    #[serde(default)]
    pub is_topic_message: bool,
}

/// The chat a message is in.
#[derive(Debug, Clone, Deserialize)]
pub struct ChatRef {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: i64,
}

/// A Telegram user.
#[derive(Debug, Clone, Deserialize)]
pub struct User {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: i64,
}

/// A press of an inline button.
#[derive(Debug, Clone, Deserialize)]
pub struct CallbackQuery {
    #[allow(clippy::missing_docs_in_private_items)]
    pub id: String,
    /// Who pressed it.
    pub from: User,
    /// The button's `callback_data`.
    pub data: Option<String>,
    /// The message the button is on; `None` when it is too old.
    pub message: Option<Message>,
}

impl Bot {
    /// The bot of `token` on the Bot API at `base`.
    pub fn new(base: &str, token: &str) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false) // read Telegram's "description" on 4xx too
            .timeout_global(Some(Duration::from_secs(30))) // fail, retry later
            .build()
            .into();
        Self {
            base: base.trim_end_matches('/').to_owned(),
            token: token.to_owned(),
            agent,
        }
    }

    /// The bot's username, such as `pyball_bot`, which commands may be addressed with.
    pub fn username(&self) -> Result<String> {
        #[derive(Deserialize)]
        struct Me {
            /// The bot's username, without the `@`.
            username: String,
        }
        Ok(self.call::<Me>("getMe", &json!({}))?.username)
    }

    /// The updates after `offset`, waiting up to [`POLL_SECONDS`] for one.
    pub fn get_updates(&self, offset: i64) -> Result<Vec<Update>> {
        let body = json!({
            "offset": offset,
            "timeout": POLL_SECONDS,
            "allowed_updates": ["message", "callback_query"],
        });
        let wait = Duration::from_secs(POLL_SECONDS + 15);
        self.post(
            "getUpdates",
            Some(wait),
            "application/json",
            body.to_string().as_bytes(),
        )
    }

    /// Send `text` to `chat_id` (in the forum topic `thread_id`, if any), in MarkdownV2,
    /// with the inline `keyboard` if any; the new message's id.
    pub fn send_message(
        &self,
        chat_id: i64,
        thread_id: Option<i64>,
        text: &str,
        keyboard: Option<Value>,
    ) -> Result<i64> {
        let mut body = markdown(chat_id, text);
        add(&mut body, "message_thread_id", thread_id);
        add(&mut body, "reply_markup", keyboard);
        Ok(self.call::<Message>("sendMessage", &body)?.message_id)
    }

    /// Answer `to` in its chat and topic, in MarkdownV2 when `markdown_text`.
    pub fn reply(&self, to: &Message, text: &str, markdown_text: bool) -> Result<()> {
        let mut body = json!({
            "chat_id": to.chat.id,
            "text": text,
            "reply_parameters": { "message_id": to.message_id },
        });
        if markdown_text {
            body["parse_mode"] = json!("MarkdownV2");
        }
        if to.is_topic_message {
            add(&mut body, "message_thread_id", to.message_thread_id);
        }
        self.call::<Value>("sendMessage", &body).map(drop)
    }

    /// Edit the message `message_id` to `text` in MarkdownV2, with the inline `keyboard`
    /// or, without one, no buttons.
    pub fn edit_message_text(
        &self,
        chat_id: i64,
        message_id: i64,
        text: &str,
        keyboard: Option<Value>,
    ) -> Result<()> {
        let mut body = markdown(chat_id, text);
        body["message_id"] = json!(message_id);
        add(&mut body, "reply_markup", keyboard);
        match self.call::<Value>("editMessageText", &body) {
            // Telegram refuses an edit that changes nothing: the message already is so.
            Err(error) if error.to_string().contains("message is not modified") => Ok(()),
            result => result.map(drop),
        }
    }

    /// Send the PNG `photo` with `caption` to `chat_id` (in the forum topic `thread_id`).
    pub fn send_photo(
        &self,
        chat_id: i64,
        thread_id: Option<i64>,
        photo: &[u8],
        caption: &str,
    ) -> Result<()> {
        let mut fields = vec![
            ("chat_id", chat_id.to_string()),
            ("caption", caption.to_owned()),
        ];
        if let Some(thread) = thread_id {
            fields.push(("message_thread_id", thread.to_string()));
        }
        let boundary = "pyball-telegram-boundary";
        let mut body = Vec::new();
        for (name, value) in fields {
            body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes());
        }
        body.extend(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"photo\"; \
                 filename=\"stats.png\"\r\nContent-Type: image/png\r\n\r\n"
            )
            .bytes(),
        );
        body.extend(photo);
        body.extend(format!("\r\n--{boundary}--\r\n").bytes());
        let kind = format!("multipart/form-data; boundary={boundary}");
        self.post::<Value>("sendPhoto", None, &kind, &body)
            .map(drop)
    }

    /// Answer the button press `id`: silently, or with `alert` shown as a dialog.
    pub fn answer_callback_query(&self, id: &str, alert: Option<&str>) -> Result<()> {
        let mut body = json!({ "callback_query_id": id });
        if let Some(text) = alert {
            body["text"] = json!(text);
            body["show_alert"] = json!(true);
        }
        self.call::<Value>("answerCallbackQuery", &body).map(drop)
    }

    /// React to the message `message_id` with `emoji`.
    pub fn set_message_reaction(&self, chat_id: i64, message_id: i64, emoji: &str) -> Result<()> {
        let body = json!({
            "chat_id": chat_id,
            "message_id": message_id,
            "reaction": [{ "type": "emoji", "emoji": emoji }],
        });
        self.call::<Value>("setMessageReaction", &body).map(drop)
    }

    /// Publish the command menu, each command with its description.
    pub fn set_my_commands(&self, commands: &[(&str, String)]) -> Result<()> {
        let list: Vec<Value> = commands
            .iter()
            .map(|(command, description)| json!({ "command": command, "description": description }))
            .collect();
        self.call::<Value>("setMyCommands", &json!({ "commands": list }))
            .map(drop)
    }

    /// Call `method` with the JSON `body`.
    fn call<T: DeserializeOwned>(&self, method: &str, body: &Value) -> Result<T> {
        self.post(
            method,
            None,
            "application/json",
            body.to_string().as_bytes(),
        )
    }

    /// POST `body` to `method`; the reply's `result`, or Telegram's `description` of why not.
    fn post<T: DeserializeOwned>(
        &self,
        method: &str,
        timeout: Option<Duration>,
        content_type: &str,
        body: &[u8],
    ) -> Result<T> {
        let url = format!("{}/bot{}/{method}", self.base, self.token);
        let mut request = self.agent.post(&url).header("Content-Type", content_type);
        if timeout.is_some() {
            request = request.config().timeout_global(timeout).build();
        }
        let mut resp = request
            .send(body)
            // the URL contains the bot token: keep it out of logs
            .map_err(|e| anyhow!(e.to_string().replace(&self.token, "<bot_token>")))
            .with_context(|| format!("cannot reach Telegram for {method}"))?;
        let status = resp.status();
        let mut reply: Value = resp.body_mut().read_json().unwrap_or(Value::Null);
        if !status.is_success() || reply["ok"] != json!(true) {
            bail!(
                "Telegram {method} failed ({status}): {}",
                reply["description"]
            );
        }
        serde_json::from_value(reply["result"].take())
            .with_context(|| format!("Telegram {method} sent an unexpected reply"))
    }
}

/// The body of a MarkdownV2 message to `chat_id`.
fn markdown(chat_id: i64, text: &str) -> Value {
    json!({ "chat_id": chat_id, "text": text, "parse_mode": "MarkdownV2" })
}

/// Set `key` of the JSON object `body` to `value`, unless it is `None`.
fn add<T: serde::Serialize>(body: &mut Value, key: &str, value: Option<T>) {
    if let Some(value) = value {
        body[key] = json!(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeBot;

    #[test]
    fn sends_markdown_to_a_topic_and_returns_the_message_id() {
        let fake = FakeBot::start();
        let keyboard = json!({ "inline_keyboard": [[{ "text": "x", "callback_data": "y" }]] });
        let id = fake
            .bot()
            .send_message(-100, Some(7), "hi", Some(keyboard.clone()))
            .unwrap();
        assert_eq!(id, 100);
        assert_eq!(
            fake.calls("sendMessage")[0].json(),
            json!({
                "chat_id": -100,
                "text": "hi",
                "parse_mode": "MarkdownV2",
                "message_thread_id": 7,
                "reply_markup": keyboard,
            })
        );
    }

    #[test]
    fn edits_and_answers_and_reacts() {
        let fake = FakeBot::start();
        let bot = fake.bot();
        bot.edit_message_text(-1, 5, "new", None).unwrap();
        bot.answer_callback_query("q1", None).unwrap();
        bot.answer_callback_query("q2", Some("no")).unwrap();
        bot.set_message_reaction(-1, 5, "👌").unwrap();
        bot.set_my_commands(&[("help", "Show this message".to_owned())])
            .unwrap();
        assert_eq!(
            fake.calls("editMessageText")[0].json(),
            json!({ "chat_id": -1, "text": "new", "parse_mode": "MarkdownV2", "message_id": 5 })
        );
        let answers = fake.calls("answerCallbackQuery");
        assert_eq!(answers[0].json(), json!({ "callback_query_id": "q1" }));
        assert_eq!(
            answers[1].json(),
            json!({ "callback_query_id": "q2", "text": "no", "show_alert": true })
        );
        assert_eq!(
            fake.calls("setMessageReaction")[0].json()["reaction"],
            json!([{ "type": "emoji", "emoji": "👌" }])
        );
        assert_eq!(
            fake.calls("setMyCommands")[0].json(),
            json!({ "commands": [{ "command": "help", "description": "Show this message" }] })
        );
    }

    #[test]
    fn an_edit_that_changes_nothing_is_not_an_error() {
        let fake = FakeBot::start();
        let reply = json!({ "ok": false, "description": "Bad Request: message is not modified" });
        fake.reply("editMessageText", 400, reply);
        fake.bot().edit_message_text(-1, 5, "same", None).unwrap();
        let other = json!({ "ok": false, "description": "Bad Request: message to edit not found" });
        fake.reply("editMessageText", 400, other);
        assert!(fake.bot().edit_message_text(-1, 5, "same", None).is_err());
    }

    #[test]
    fn replies_in_the_topic_the_message_is_in() {
        let fake = FakeBot::start();
        let message = |topic: bool| Message {
            message_id: 9,
            chat: ChatRef { id: -1 },
            from: None,
            text: None,
            message_thread_id: Some(4),
            is_topic_message: topic,
        };
        fake.bot().reply(&message(true), "a", false).unwrap();
        fake.bot().reply(&message(false), "b", true).unwrap();
        let calls = fake.calls("sendMessage");
        assert_eq!(
            calls[0].json(),
            json!({
                "chat_id": -1,
                "text": "a",
                "reply_parameters": { "message_id": 9 },
                "message_thread_id": 4,
            })
        );
        assert_eq!(calls[1].json()["parse_mode"], "MarkdownV2");
        assert!(calls[1].json().get("message_thread_id").is_none());
    }

    #[test]
    fn sends_a_photo_as_multipart() {
        let fake = FakeBot::start();
        fake.bot()
            .send_photo(-1, Some(3), &[0x89, b'P', b'N', b'G'], "Stats")
            .unwrap();
        let body = String::from_utf8_lossy(&fake.calls("sendPhoto")[0].body).into_owned();
        for part in [
            "name=\"chat_id\"\r\n\r\n-1",
            "name=\"message_thread_id\"\r\n\r\n3",
            "name=\"caption\"\r\n\r\nStats",
            "name=\"photo\"; filename=\"stats.png\"",
        ] {
            assert!(body.contains(part), "{part} not in {body}");
        }
    }

    #[test]
    fn knows_its_username() {
        let fake = FakeBot::start();
        fake.reply(
            "getMe",
            200,
            json!({ "ok": true, "result": { "id": 1, "username": "pyball_bot" } }),
        );
        assert_eq!(fake.bot().username().unwrap(), "pyball_bot");
    }

    #[test]
    fn reads_updates() {
        let fake = FakeBot::start();
        fake.reply(
            "getUpdates",
            200,
            json!({ "ok": true, "result": [
                { "update_id": 10, "message": { "message_id": 1, "chat": { "id": -1 },
                    "from": { "id": 5 }, "text": "/help" } },
                { "update_id": 11, "callback_query": { "id": "q", "from": { "id": 5 },
                    "data": "join:2026-01-01T20:00" } },
            ] }),
        );
        let updates = fake.bot().get_updates(0).unwrap();
        assert_eq!(updates.len(), 2);
        assert_eq!(
            updates[0].message.as_ref().unwrap().text.as_deref(),
            Some("/help")
        );
        assert_eq!(updates[1].callback_query.as_ref().unwrap().from.id, 5);
        assert_eq!(fake.calls("getUpdates")[0].json()["offset"], 0);
    }

    #[test]
    fn reports_telegrams_description_of_a_failure() {
        let fake = FakeBot::start();
        fake.reply(
            "sendMessage",
            400,
            json!({ "ok": false, "description": "Bad Request: chat not found" }),
        );
        let err = fake
            .bot()
            .send_message(1, None, "x", None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("chat not found"), "{err}");
    }

    #[test]
    fn keeps_the_token_out_of_errors() {
        let bot = Bot::new("http://127.0.0.1:1", "123:secret");
        let err = format!("{:#}", bot.send_message(1, None, "x", None).unwrap_err());
        assert!(!err.contains("secret"), "{err}");
    }
}
