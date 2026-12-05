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

//! The bot's commands: /help for everyone, the rest for admins only.

use anyhow::Result;
use chrono::Local;

use crate::api::{ACTIVE, MEETUPS, Meetup, PLAYERS, STATS};
use crate::bot::{Message, Update};
use crate::callbacks::button_pressed;
use crate::callups::Callups;
use crate::dates;
use crate::formatters::escape;
use crate::fuzzy::match_name;
use crate::state::LinkStore;

/// The commands of the menu, in the order they are listed.
pub const COMMANDS: [&str; 5] = [
    "help",
    "player_link",
    "player_unlink",
    "meetup_show",
    "meetup_stats",
];
/// What `/meetup_stats` calls the stats of the season.
const SEASON: [&str; 2] = ["temporada", "season"];
/// What `/meetup_stats` calls the stats of all time.
const ALL_TIME: [&str; 2] = ["historico", "alltime"];
/// How a date is written in `/meetup_show`, for the usage message.
const DATE_FORMAT: &str = "YYYY-MM-DD HH:MM";

/// Publish the command menu.
pub fn register_commands(callups: &Callups) -> Result<()> {
    let menu: Vec<(&str, String)> = COMMANDS
        .iter()
        .map(|name| (*name, callups.fmt.t(&format!("desc_{name}"), &[])))
        .collect();
    callups.bot.set_my_commands(&menu)
}

/// Handle one update: a button pressed, or a command to the bot named `bot_name`.
pub fn handle_update(callups: &Callups, bot_name: &str, update: &Update) -> Result<()> {
    if let Some(query) = &update.callback_query {
        return button_pressed(callups, query);
    }
    let Some(message) = &update.message else {
        return Ok(());
    };
    let Some((name, args)) = parse_command(message.text.as_deref().unwrap_or_default(), bot_name)
    else {
        return Ok(());
    };
    let args: Vec<&str> = args.split_whitespace().collect();
    match name.as_str() {
        "help" => callups.bot.reply(message, &render_help(callups), true),
        "player_link" | "p_link" => admin(callups, message, |m| link(callups, m, &args)),
        "player_unlink" | "p_unlink" => admin(callups, message, |m| unlink(callups, m, &args)),
        "meetup_show" | "m_show" => admin(callups, message, |m| show(callups, m, &args)),
        "meetup_stats" | "m_stats" => admin(callups, message, |m| stats(callups, m, &args)),
        _ => Ok(()),
    }
}

/// The lowercase command of `text` and what follows it, `None` if `text` is not a command
/// to the bot `bot_name`: `/name`, or `/name@bot_name`.
fn parse_command(text: &str, bot_name: &str) -> Option<(String, String)> {
    let rest = text.strip_prefix('/')?;
    let (word, args) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let (name, addressed) = match word.split_once('@') {
        Some((name, to)) => (name, Some(to)),
        None => (word, None),
    };
    if addressed.is_some_and(|to| !to.eq_ignore_ascii_case(bot_name)) {
        return None;
    }
    Some((name.to_lowercase(), args.trim().to_owned()))
}

/// Run `command` only for admins; tell anyone else they may not.
fn admin(
    callups: &Callups,
    message: &Message,
    command: impl FnOnce(&Message) -> Result<()>,
) -> Result<()> {
    let Some(user) = &message.from else {
        return Ok(());
    };
    if !callups.config.is_admin(user.id) {
        eprintln!("warning: Unauthorized command from user ID {}", user.id);
        return reply(callups, message, "cmd_unauthorized", false);
    }
    command(message)
}

/// `/player_link <name>, <telegram id>`: let that Telegram user use the buttons.
fn link(callups: &Callups, message: &Message, args: &[&str]) -> Result<()> {
    let (name, raw_id) = args.join(" ").split_once(',').map_or_else(
        || (args.join(" "), String::new()),
        |(name, id)| (name.to_owned(), id.to_owned()),
    );
    if name.trim().is_empty() || raw_id.trim().is_empty() {
        return reply(callups, message, "cmd_link_usage", true);
    }
    let Ok(telegram_id) = raw_id.trim().parse::<i64>() else {
        return reply(callups, message, "cmd_bad_id", false);
    };
    let Some(player_id) = find_player(callups, &name)? else {
        return reply(callups, message, "cmd_no_player", false);
    };
    let links = LinkStore::new(callups.config.mapping_file());
    match links.player_id(telegram_id)? {
        Some(linked) if linked == player_id => reply(callups, message, "cmd_same_link", false),
        Some(_) => reply(callups, message, "cmd_other_link", false),
        None => {
            links.link(telegram_id, &player_id)?;
            react_ok(callups, message)
        }
    }
}

/// `/player_unlink <name>`: remove the player's Telegram link.
fn unlink(callups: &Callups, message: &Message, args: &[&str]) -> Result<()> {
    let name = args.join(" ");
    if name.trim().is_empty() {
        return reply(callups, message, "cmd_unlink_usage", true);
    }
    let Some(player_id) = find_player(callups, &name)? else {
        return reply(callups, message, "cmd_no_player", false);
    };
    let links = LinkStore::new(callups.config.mapping_file());
    let Some(telegram_id) = links.telegram_id(&player_id)? else {
        return reply(callups, message, "cmd_not_linked", false);
    };
    links.unlink(telegram_id)?;
    react_ok(callups, message)
}

/// `/meetup_show [date]`: repost the callup of the active meetup, or of that date.
fn show(callups: &Callups, message: &Message, args: &[&str]) -> Result<()> {
    let Some(meetup) = resolve_meetup(callups, message, args)? else {
        return Ok(());
    };
    let posted = (|| {
        callups.send_regulars(&meetup)?;
        let (_, groups) = callups.players()?;
        let has_substitutes = meetup
            .players
            .iter()
            .any(|p| groups.get(p).is_some_and(|g| g == "substitute"));
        if has_substitutes && callups.config.substitutes_meetups.is_set() {
            callups.send_substitutes(&meetup)?;
        }
        Ok::<_, anyhow::Error>(())
    })();
    match posted {
        Ok(()) => react_ok(callups, message),
        Err(error) => {
            eprintln!("error: Could not show the meetup: {error:#}");
            reply(callups, message, "cmd_show_error", false)
        }
    }
}

/// `/meetup_stats season|alltime`: send that stats image here.
fn stats(callups: &Callups, message: &Message, args: &[&str]) -> Result<()> {
    let Some(scope) = args
        .first()
        .filter(|a| SEASON.contains(a) || ALL_TIME.contains(a))
    else {
        return reply(callups, message, "cmd_stats_usage", true);
    };
    let season = SEASON.contains(scope);
    let chat = callups.config.regulars_stats;
    let thread = if message.chat.id == chat.chat_id {
        chat.thread_id
    } else {
        None
    };
    let sent = (|| {
        let scope = if season { "season" } else { "alltime" };
        let png = callups.api.call_bytes(&STATS, &[("scope", scope)])?;
        let caption = callups.fmt.t(
            if season {
                "cmd_stats_season"
            } else {
                "cmd_stats_alltime"
            },
            &[],
        );
        callups
            .bot
            .send_photo(message.chat.id, thread, &png, &caption)
    })();
    match sent {
        Ok(()) => react_ok(callups, message),
        Err(error) => {
            eprintln!("error: Could not send the stats: {error:#}");
            reply(callups, message, "cmd_stats_error", false)
        }
    }
}

/// The meetup at the date in `args`, or the active one; replies if there is none.
fn resolve_meetup(callups: &Callups, message: &Message, args: &[&str]) -> Result<Option<Meetup>> {
    if let [date, time, ..] = args {
        let Some(date) = dates::from_input(&format!("{date} {time}")) else {
            let example = Local::now().format(dates::INPUT).to_string();
            let text = callups.fmt.t(
                "cmd_date_usage",
                &[("fmt", DATE_FORMAT), ("example", &example)],
            );
            callups.bot.reply(message, &text, true)?;
            return Ok(None);
        };
        let found = callups.api.call_params(&MEETUPS, &[], &[("date", &date)])?;
        if found.is_empty() {
            reply(callups, message, "cmd_no_meetup_date", false)?;
        }
        return Ok(found.into_iter().next());
    }
    let active = callups.api.call_optional(&ACTIVE, "")?;
    if active.is_none() {
        reply(callups, message, "cmd_no_active", false)?;
    }
    Ok(active)
}

/// The id of the one player `name` names, `None` if it names none or several.
fn find_player(callups: &Callups, name: &str) -> Result<Option<String>> {
    let players = callups.api.call(&PLAYERS, "")?;
    let names: Vec<&str> = players.iter().map(|p| p.name.as_str()).collect();
    Ok(match_name(name, &names).map(|i| players[i].id.clone()))
}

/// Reply with the message `key`, in MarkdownV2 if `markdown`.
fn reply(callups: &Callups, message: &Message, key: &str, markdown: bool) -> Result<()> {
    callups
        .bot
        .reply(message, &callups.fmt.t(key, &[]), markdown)
}

/// React 👌 to `message`, or reply 👌 where reactions are not allowed.
fn react_ok(callups: &Callups, message: &Message) -> Result<()> {
    let reacted = callups
        .bot
        .set_message_reaction(message.chat.id, message.message_id, "👌");
    if let Err(error) = reacted {
        eprintln!(
            "warning: Could not react to {}: {error:#}",
            message.message_id
        );
        callups.bot.reply(message, "👌", false)?;
    }
    Ok(())
}

/// The /help message: every command under its category.
fn render_help(callups: &Callups) -> String {
    let mut lines = vec![callups.fmt.t("help_title", &[])];
    let mut category = String::new();
    for name in COMMANDS {
        let current = callups
            .fmt
            .t(&format!("category_{}", category_of(name)), &[]);
        if current != category {
            lines.extend([String::new(), format!("*{current}:*")]);
            category = current;
        }
        let description = escape(&callups.fmt.t(&format!("desc_{name}"), &[]));
        lines.push(format!("`/{name}` \\- {description}"));
    }
    lines.join("\n")
}

/// The category of a command: `player`, `meetup` or `general`.
fn category_of(name: &str) -> &'static str {
    match name.split_once('_') {
        Some(("player", _)) => "player",
        Some(("meetup", _)) => "meetup",
        _ => "general",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::bot::{ChatRef, User};
    use crate::testing::{Harness, LUIS, SUB, meetup_with};

    fn update(user_id: i64, chat_id: i64, text: &str) -> Update {
        Update {
            update_id: 1,
            callback_query: None,
            message: Some(Message {
                message_id: 3,
                chat: ChatRef { id: chat_id },
                from: Some(User { id: user_id }),
                text: Some(text.into()),
                message_thread_id: None,
                is_topic_message: false,
            }),
        }
    }

    fn run(h: &Harness, user_id: i64, chat_id: i64, text: &str) {
        handle_update(&h.callups, "pyball_bot", &update(user_id, chat_id, text)).unwrap();
    }

    fn replies(h: &Harness) -> Vec<String> {
        let sent = h.telegram.calls("sendMessage");
        sent.iter()
            .map(|c| c.json()["text"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn commands_are_parsed_with_their_aliases_and_the_bots_name() {
        assert_eq!(
            parse_command("/p_link  Luis, 7", "b"),
            Some(("p_link".into(), "Luis, 7".into()))
        );
        assert_eq!(
            parse_command("/HELP@B", "b"),
            Some(("help".into(), String::new()))
        );
        assert_eq!(parse_command("/help@other_bot", "b"), None);
        assert_eq!(parse_command("hello /help", "b"), None);
    }

    #[test]
    fn help_lists_the_commands_to_anyone() {
        let h = Harness::new();
        run(&h, 99, -10, "/help");
        let text = &replies(&h)[0];
        assert!(text.contains("`/meetup_stats`"), "{text}");
        assert!(text.starts_with(
            "*Comandos disponibles:*\n\n*General:*\n`/help` \\- Muestra este mensaje"
        ));
        assert_eq!(
            h.telegram.calls("sendMessage")[0].json()["parse_mode"],
            "MarkdownV2"
        );
    }

    #[test]
    fn the_menu_has_every_command_described() {
        let h = Harness::new();
        register_commands(&h.callups).unwrap();
        let commands = h.telegram.calls("setMyCommands")[0].json();
        assert_eq!(commands["commands"].as_array().unwrap().len(), 5);
        assert_eq!(
            commands["commands"][0],
            json!({ "command": "help", "description": "Muestra este mensaje" })
        );
    }

    #[test]
    fn non_admins_are_refused_before_anything_happens() {
        let h = Harness::new();
        run(&h, 99, -10, "/player_link Luis, 7");
        assert!(replies(&h)[0].contains("No autorizado"));
        assert!(h.core.calls().is_empty());
    }

    #[test]
    fn link_matches_the_name_fuzzily_and_reacts() {
        let h = Harness::new();
        run(&h, 1, -10, "/player_link Lui, 7");
        assert_eq!(
            LinkStore::new(h.callups.config.mapping_file())
                .player_id(7)
                .unwrap()
                .as_deref(),
            Some(LUIS)
        );
        assert_eq!(h.telegram.calls("setMessageReaction").len(), 1);

        run(&h, 1, -10, "/p_link Luis, 7");
        run(&h, 1, -10, "/p_link Manu, 7");
        run(&h, 1, -10, "/p_link Luis, x");
        run(&h, 1, -10, "/p_link Pedro, 8");
        run(&h, 1, -10, "/p_link Luis");
        let texts = replies(&h);
        for expected in [
            "ya está vinculado a este jugador",
            "ya está vinculado a otro jugador",
            "ID de Telegram no válido",
            "No se encontró ningún jugador",
            "Uso:",
        ] {
            assert!(
                texts.iter().any(|t| t.contains(expected)),
                "{expected} not in {texts:?}"
            );
        }
    }

    #[test]
    fn unlink_removes_the_link() {
        let h = Harness::new();
        let links = LinkStore::new(h.callups.config.mapping_file());
        links.link(7, SUB).unwrap();
        run(&h, 1, -10, "/player_unlink Manu");
        assert_eq!(links.player_id(7).unwrap(), None);
        run(&h, 1, -10, "/player_unlink Manu");
        assert!(
            replies(&h)[0].contains("no está vinculado"),
            "{:?}",
            replies(&h)
        );
    }

    #[test]
    fn show_reposts_the_active_meetup_and_its_substitutes() {
        let h = Harness::new();
        h.core.route(
            "GET",
            "/meetups/active",
            meetup_with(json!({ "players": [LUIS, SUB] })),
        );
        run(&h, 1, -10, "/meetup_show");
        let chats: Vec<i64> = h
            .telegram
            .calls("sendMessage")
            .iter()
            .map(|c| c.json()["chat_id"].as_i64().unwrap())
            .collect();
        assert_eq!(chats, [-10, -20]);
        assert_eq!(h.telegram.calls("setMessageReaction").len(), 1);
    }

    #[test]
    fn show_takes_a_date_in_iso_order() {
        let h = Harness::new();
        h.core.route(
            "GET",
            "/meetups?date=2026-11-25T20%3A00%3A00",
            json!([crate::testing::meetup()]),
        );
        run(&h, 1, -10, "/meetup_show 2026-11-25 20:00");
        assert_eq!(h.telegram.calls("sendMessage").len(), 1);

        h.core
            .route("GET", "/meetups?date=2026-11-26T20%3A00%3A00", json!([]));
        run(&h, 1, -10, "/meetup_show 2026-11-26 20:00");
        run(&h, 1, -10, "/meetup_show 25/11/2026 20:00");
        let texts = replies(&h);
        assert!(texts[1].contains("No existe ningún meetup"), "{texts:?}");
        assert!(
            texts[2].contains("Formato: `YYYY-MM-DD HH:MM`"),
            "{texts:?}"
        );
    }

    #[test]
    fn show_without_an_active_meetup_says_so() {
        let h = Harness::new();
        run(&h, 1, -10, "/meetup_show");
        assert_eq!(replies(&h), ["No hay ningún partido activo."]);
        assert!(h.telegram.calls("setMessageReaction").is_empty());
    }

    #[test]
    fn stats_in_the_stats_chat_go_to_its_topic() {
        let h = Harness::new();
        h.core
            .bytes("GET", "/stats.png?scope=alltime", b"png".to_vec());
        run(&h, 1, -30, "/meetup_stats historico");
        assert!(
            h.core
                .calls()
                .contains(&"GET /stats.png?scope=alltime".to_owned())
        );
        let body = String::from_utf8_lossy(&h.telegram.calls("sendPhoto")[0].body).into_owned();
        assert!(
            body.contains("name=\"message_thread_id\"\r\n\r\n7"),
            "{body}"
        );
        assert!(body.contains("📊 Histórico"), "{body}");

        run(&h, 1, -11, "/meetup_stats nope");
        assert!(replies(&h)[0].contains("/meetup_stats"));
    }

    #[test]
    fn stats_elsewhere_have_no_topic_and_a_failure_is_replied() {
        let h = Harness::new();
        run(&h, 1, -11, "/meetup_stats season"); // the core has no stats
        assert!(h.telegram.calls("sendPhoto").is_empty());
        assert!(replies(&h)[0].contains("Error"), "{:?}", replies(&h));
    }
}
