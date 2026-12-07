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

//! Telegram bot that switches each club's Caddy routing on or off.
//!
//! A club is a directory under `FUNNEL_APPS_DIR`. It is routed while `enabled/<club>`
//! exists in `FUNNEL_CADDY_DIR`, holding `import club <club> <port>` with the `PORT` of
//! the club's `.env`. The apps keep running: only the routing changes.

mod clubs;
mod telegram;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use serde_json::{Value, json};

use clubs::Clubs;
use telegram::{Bot, CallbackQuery, Message, Update};

/// The running bot.
struct Funnel {
    /// The Bot API.
    bot: Bot,
    /// The bot's username, which `/caddy` may be addressed with.
    username: String,
    /// The Telegram user ids allowed to use the bot.
    admin_ids: Vec<String>,
    /// The clubs and their routing.
    clubs: Clubs,
}

/// Read the bot settings from the environment and start polling.
fn main() -> Result<()> {
    let var = |name| std::env::var(name).ok();
    let (Some(token), Some(admin_ids)) = (var("FUNNEL_BOT_TOKEN"), var("FUNNEL_ADMIN_IDS")) else {
        eprintln!("Both FUNNEL_BOT_TOKEN and FUNNEL_ADMIN_IDS must be in the environment");
        std::process::exit(1);
    };
    let home = PathBuf::from(var("HOME").unwrap_or_default());
    let dir = |name, default| var(name).map_or_else(|| home.join(default), PathBuf::from);
    let bot = Bot::new(telegram::API_URL, &token);
    let funnel = Funnel {
        username: bot.username()?,
        bot,
        admin_ids: admin_ids.split(',').map(str::to_owned).collect(),
        clubs: Clubs {
            apps: dir("FUNNEL_APPS_DIR", "pyball"),
            caddy: dir("FUNNEL_CADDY_DIR", "caddy"),
            docker: "docker",
        },
    };
    println!("🤖 Caddy Control Bot starting...");
    funnel.poll()
}

impl Funnel {
    /// Handle every update, one at a time; a failed one is logged and skipped.
    fn poll(&self) -> ! {
        let mut offset = 0;
        loop {
            let updates = match self.bot.get_updates(offset) {
                Ok(updates) => updates,
                Err(error) => {
                    eprintln!("error: Could not poll Telegram: {error:#}");
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            };
            for update in updates {
                offset = update.update_id + 1;
                if let Err(error) = self.handle(&update) {
                    eprintln!("error: Could not handle an update: {error:#}");
                }
            }
        }
    }

    /// Route an update to `/caddy` or to a button press.
    fn handle(&self, update: &Update) -> Result<()> {
        if let Some(query) = &update.callback_query {
            return self.press(query);
        }
        match &update.message {
            Some(message) if self.is_caddy_command(message) => self.send_panel(message),
            _ => Ok(()),
        }
    }

    /// Whether the message starts with `/caddy`, addressed to this bot or to none.
    fn is_caddy_command(&self, message: &Message) -> bool {
        let Some(entity) = message.entities.first() else {
            return false;
        };
        if entity.kind != "bot_command" || entity.offset != 0 {
            return false;
        }
        let text = message.text.as_deref().unwrap_or_default();
        let Some(command) = text.get(1..entity.length) else {
            return false;
        };
        let (name, to) = command.split_once('@').unwrap_or((command, &self.username));
        name.eq_ignore_ascii_case("caddy") && to.eq_ignore_ascii_case(&self.username)
    }

    /// Send the control panel to an admin.
    fn send_panel(&self, to: &Message) -> Result<()> {
        if !to.from.as_ref().is_some_and(|user| self.is_admin(user.id)) {
            return Ok(());
        }
        self.bot.reply(to, &self.panel()?, self.keyboard()?)
    }

    /// Run a panel button's command and re-render the panel.
    fn press(&self, query: &CallbackQuery) -> Result<()> {
        if !self.is_admin(query.from.id) {
            return self.bot.answer(&query.id, Some("⛔ Acceso denegado."));
        }
        self.bot.answer(&query.id, None)?;

        let data = query.data.as_deref().unwrap_or_default();
        let (Some((club, action)), Some(message)) = (self.clubs.parse(data)?, &query.message)
        else {
            return Ok(());
        };
        if action == "log" {
            return self.send_logs(message, club);
        }

        let running = format!("⏳ Ejecutando: <code>{}</code>…", escape(data));
        self.bot.edit(message, &running, None)?;
        let error = match action {
            "reset" => self.clubs.reset()?,
            "on" => self.clubs.switch_on(club)?,
            _ => self.clubs.switch_off(club)?,
        };
        let mut text = self.panel()?;
        if let Some(error) = error {
            text = format!("⚠️ {}\n\n{text}", escape(&error));
        }
        self.bot.edit(message, &text, Some(self.keyboard()?))
    }

    /// Send the club's last 100 log lines as a text file.
    fn send_logs(&self, message: &Message, club: &str) -> Result<()> {
        let waiting = format!("⏳ Obteniendo los logs de <b>{}</b>…", escape(club));
        self.bot.edit(message, &waiting, None)?;
        let logs = self.clubs.logs(club)?;
        // A message too old to be accessible has no date: there is nothing to reply to.
        if message.date != 0 {
            self.bot
                .reply_document(message, &format!("{club}-logs.txt"), &logs)?;
        }
        self.bot
            .edit(message, &self.panel()?, Some(self.keyboard()?))
    }

    /// Whether the Telegram user may use the bot.
    fn is_admin(&self, user_id: i64) -> bool {
        self.admin_ids.contains(&user_id.to_string())
    }

    /// Each club's port and routing state, as Telegram HTML.
    fn panel(&self) -> Result<String> {
        let enabled = self.clubs.enabled()?;
        let lines: Vec<String> = self
            .clubs
            .list()?
            .iter()
            .map(|club| {
                format!(
                    "🔹 {} (port {}): {}",
                    escape(&capitalize(club)),
                    self.clubs.port(club).as_deref().unwrap_or("?"),
                    if enabled.contains(club) {
                        "🟢 ON"
                    } else {
                        "🔴 OFF"
                    },
                )
            })
            .collect();
        Ok(format!(
            "🎛 <b>Panel de control de Caddy</b>\n\n\
             📊 <b>Acceso web actual:</b>\n{}\n\n\
             <i>Las apps siguen corriendo; solo cambia el routing de Caddy.</i>",
            lines.join("\n")
        ))
    }

    /// One row of buttons per club, then the reset button.
    fn keyboard(&self) -> Result<Value> {
        let button = |text: String, data: String| json!({ "text": text, "callback_data": data });
        let mut rows: Vec<Vec<Value>> = self
            .clubs
            .list()?
            .iter()
            .map(|club| {
                let name = capitalize(club);
                vec![
                    button(format!("🟢 {name} ON"), format!("{club} on")),
                    button(format!("🔴 {name} OFF"), format!("{club} off")),
                    button("📃 Logs".into(), format!("{club} log")),
                ]
            })
            .collect();
        rows.push(vec![button(
            "⚠️ RESET (cortar todo)".into(),
            "reset".into(),
        )]);
        Ok(json!({ "inline_keyboard": rows }))
    }
}

/// `text` with the first letter in upper case and the rest in lower case.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

/// `text` as it is written in Telegram HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::*;
    use clubs::tests::Workspace;

    /// The requests a fake Bot API received: the method and the body.
    type Calls = Arc<Mutex<Vec<(String, String)>>>;

    /// A bot of admin 1, on a fake Bot API and a temporary workspace.
    fn funnel() -> (Funnel, Calls, Workspace) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let calls = Calls::default();
        let seen = Arc::clone(&calls);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut reader = BufReader::new(stream.unwrap());
                let (mut method, mut length, mut line) = (String::new(), 0, String::new());
                while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                    if let Some(path) = line.strip_prefix("POST /bot1:a/") {
                        method = path.split(' ').next().unwrap().to_owned();
                    }
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                        length = n.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                seen.lock()
                    .unwrap()
                    .push((method, String::from_utf8(body).unwrap()));
                let reply = r#"{"ok":true,"result":{}}"#;
                write!(
                    reader.get_mut(),
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{reply}",
                    reply.len()
                )
                .unwrap();
            }
        });
        let workspace = Workspace::new();
        let funnel = Funnel {
            bot: Bot::new(&url, "1:a"),
            username: "funnel_bot".into(),
            admin_ids: vec!["1".into()],
            clubs: workspace.clubs(),
        };
        (funnel, calls, workspace)
    }

    /// The update of the user `from` sending `text`, a command, in a group.
    fn command(from: i64, text: &str) -> Update {
        let length = text.split(' ').next().unwrap().len();
        serde_json::from_value(json!({ "update_id": 1, "message": {
            "message_id": 5, "date": 1, "chat": { "id": -9, "type": "group" },
            "from": { "id": from }, "text": text,
            "entities": [{ "type": "bot_command", "offset": 0, "length": length }],
        }}))
        .unwrap()
    }

    /// The update of the user `from` pressing the button `data`.
    fn press(from: i64, data: &str) -> Update {
        serde_json::from_value(json!({ "update_id": 2, "callback_query": {
            "id": "q", "from": { "id": from }, "data": data,
            "message": { "message_id": 7, "date": 1, "chat": { "id": -9, "type": "group" } },
        }}))
        .unwrap()
    }

    /// The methods called, in order.
    fn methods(calls: &Calls) -> Vec<String> {
        calls.lock().unwrap().iter().map(|c| c.0.clone()).collect()
    }

    #[test]
    fn only_an_admin_gets_the_panel() {
        let (funnel, calls, _workspace) = funnel();
        for update in [
            command(2, "/caddy"),
            command(1, "/caddy@other_bot"),
            command(1, "/other"),
        ] {
            funnel.handle(&update).unwrap();
        }
        assert!(methods(&calls).is_empty());

        funnel.handle(&command(1, "/caddy@Funnel_Bot now")).unwrap();
        let body: Value = serde_json::from_str(&calls.lock().unwrap()[0].1).unwrap();
        assert_eq!(body["reply_parameters"]["message_id"], 5);
        let panel = body["text"].as_str().unwrap();
        assert!(panel.contains("Tensores (port 8000): 🔴 OFF"), "{panel}");
        assert!(panel.contains("Noport (port ?): 🔴 OFF"), "{panel}");
        assert_eq!(
            body["reply_markup"]["inline_keyboard"][3][0]["callback_data"],
            "reset"
        );
    }

    #[test]
    fn a_button_switches_the_club_and_renders_the_panel_again() {
        let (funnel, calls, _workspace) = funnel();
        funnel.handle(&press(2, "tensores on")).unwrap();
        assert_eq!(methods(&calls), ["answerCallbackQuery"]);
        assert!(funnel.clubs.enabled().unwrap().is_empty());

        funnel.handle(&press(1, "tensores on")).unwrap();
        assert_eq!(
            methods(&calls)[1..],
            ["answerCallbackQuery", "editMessageText", "editMessageText"]
        );
        let last = calls.lock().unwrap().last().unwrap().1.clone();
        assert!(last.contains("Tensores (port 8000): 🟢 ON"), "{last}");
    }

    #[test]
    fn the_logs_button_sends_a_file() {
        let (funnel, calls, _workspace) = funnel();
        funnel.handle(&press(1, "tensores log")).unwrap();
        assert_eq!(
            methods(&calls),
            [
                "answerCallbackQuery",
                "editMessageText",
                "sendDocument",
                "editMessageText"
            ]
        );
        let document = calls.lock().unwrap()[2].1.clone();
        assert!(document.contains("filename=\"tensores-logs.txt\""));
        assert!(document.contains("compose logs --tail 100"));
    }
}
