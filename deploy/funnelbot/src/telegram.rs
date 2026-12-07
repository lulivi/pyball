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

//! The calls funnelbot makes to the Telegram Bot API.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde_json::{Value, json};

/// Where the Bot API is.
pub const API_URL: &str = "https://api.telegram.org";

/// How long Telegram holds a `getUpdates` call open waiting for one, in seconds.
const POLL_SECONDS: u64 = 30;

/// Something that happened to the bot.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct Update {
    pub update_id: i64,
    pub message: Option<Message>,
    pub callback_query: Option<CallbackQuery>,
}

/// A chat message.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct Message {
    pub message_id: i64,
    /// 0 when the message is no longer accessible.
    pub date: i64,
    pub chat: Chat,
    pub from: Option<User>,
    pub text: Option<String>,
    #[serde(default)]
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub is_topic_message: bool,
    pub message_thread_id: Option<i64>,
}

/// A press of one of a message's buttons.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct CallbackQuery {
    pub id: String,
    pub from: User,
    pub data: Option<String>,
    pub message: Option<Message>,
}

/// A chat.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct Chat {
    pub id: i64,
    #[serde(rename = "type")]
    pub kind: String,
}

/// A Telegram user.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct User {
    pub id: i64,
}

/// A marked part of a message's text.
#[derive(Deserialize)]
#[allow(clippy::missing_docs_in_private_items)]
pub struct Entity {
    #[serde(rename = "type")]
    pub kind: String,
    pub offset: usize,
    pub length: usize,
}

/// A bot on the Bot API.
pub struct Bot {
    /// The Bot API's address.
    base: String,
    /// The bot's token.
    token: String,
    /// The HTTP client.
    agent: ureq::Agent,
}

impl Bot {
    /// The bot of `token` on the Bot API at `base`.
    pub fn new(base: &str, token: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false) // read Telegram's "description" on 4xx too
            // longer than a poll, so only a dead connection reaches it
            .timeout_global(Some(Duration::from_secs(POLL_SECONDS + 15)))
            .build()
            .into();
        Self {
            base: base.to_owned(),
            token: token.to_owned(),
            agent,
        }
    }

    /// The bot's username, without the `@`.
    pub fn username(&self) -> Result<String> {
        let me = self.call("getMe", &json!({}))?;
        let username = me["username"].as_str().context("getMe sent no username")?;
        Ok(username.to_owned())
    }

    /// The updates from `offset` on, waiting up to [`POLL_SECONDS`] for one.
    pub fn get_updates(&self, offset: i64) -> Result<Vec<Update>> {
        let body = json!({
            "offset": offset,
            "timeout": POLL_SECONDS,
            "allowed_updates": ["message", "callback_query"],
        });
        serde_json::from_value(self.call("getUpdates", &body)?)
            .context("Telegram getUpdates sent an unexpected reply")
    }

    /// Answer `to` with an HTML message and its buttons, quoting it outside private chats.
    pub fn reply(&self, to: &Message, text: &str, keyboard: Value) -> Result<()> {
        let mut body = json!({
            "chat_id": to.chat.id,
            "text": text,
            "parse_mode": "HTML",
            "reply_markup": keyboard,
        });
        if to.chat.kind != "private" {
            body["reply_parameters"] = json!({ "message_id": to.message_id });
        }
        if to.is_topic_message {
            body["message_thread_id"] = json!(to.message_thread_id);
        }
        self.call("sendMessage", &body).map(drop)
    }

    /// Replace the message's text, in HTML, and its buttons: none without a `keyboard`.
    pub fn edit(&self, message: &Message, text: &str, keyboard: Option<Value>) -> Result<()> {
        let mut body = json!({
            "chat_id": message.chat.id,
            "message_id": message.message_id,
            "text": text,
            "parse_mode": "HTML",
        });
        if let Some(keyboard) = keyboard {
            body["reply_markup"] = keyboard;
        }
        match self.call("editMessageText", &body) {
            // Telegram refuses an edit that changes nothing: the message already is so.
            Err(error) if error.to_string().contains("message is not modified") => Ok(()),
            result => result.map(drop),
        }
    }

    /// Send a text file in answer to `to`, quoting it outside private chats.
    pub fn reply_document(&self, to: &Message, name: &str, content: &[u8]) -> Result<()> {
        let mut fields = vec![("chat_id", to.chat.id.to_string())];
        if to.chat.kind != "private" {
            let quoted = json!({ "message_id": to.message_id });
            fields.push(("reply_parameters", quoted.to_string()));
        }
        if let Some(thread) = to.message_thread_id.filter(|_| to.is_topic_message) {
            fields.push(("message_thread_id", thread.to_string()));
        }
        let boundary = "pyball-funnelbot-boundary";
        let mut body = Vec::new();
        for (field, value) in fields {
            body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"\r\n\r\n{value}\r\n").bytes());
        }
        body.extend(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"document\"; \
                 filename=\"{name}\"\r\nContent-Type: text/plain\r\n\r\n"
            )
            .bytes(),
        );
        body.extend(content);
        body.extend(format!("\r\n--{boundary}--\r\n").bytes());
        let kind = format!("multipart/form-data; boundary={boundary}");
        self.post("sendDocument", &kind, &body).map(drop)
    }

    /// Answer a button press: silently, or with `alert` shown as a dialog.
    pub fn answer(&self, query_id: &str, alert: Option<&str>) -> Result<()> {
        let mut body = json!({ "callback_query_id": query_id });
        if let Some(text) = alert {
            body["text"] = json!(text);
            body["show_alert"] = json!(true);
        }
        self.call("answerCallbackQuery", &body).map(drop)
    }

    /// Call `method` with the JSON `body`.
    fn call(&self, method: &str, body: &Value) -> Result<Value> {
        self.post(method, "application/json", body.to_string().as_bytes())
    }

    /// POST `body` to `method`; the reply's `result`, or Telegram's `description` of why not.
    fn post(&self, method: &str, content_type: &str, body: &[u8]) -> Result<Value> {
        let url = format!("{}/bot{}/{method}", self.base, self.token);
        let mut response = self
            .agent
            .post(&url)
            .header("Content-Type", content_type)
            .send(body)
            // the URL contains the bot token: keep it out of logs
            .map_err(|e| anyhow!(e.to_string().replace(&self.token, "<bot_token>")))
            .with_context(|| format!("cannot reach Telegram for {method}"))?;
        let status = response.status();
        let mut reply: Value = response.body_mut().read_json().unwrap_or(Value::Null);
        if !status.is_success() || reply["ok"] != json!(true) {
            bail!(
                "Telegram {method} failed ({status}): {}",
                reply["description"]
            );
        }
        Ok(reply["result"].take())
    }
}
