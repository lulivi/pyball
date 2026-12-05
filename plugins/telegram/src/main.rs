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

//! telegram: the Telegram bot of PyBall: callups with join/leave buttons, the substitutes
//! callup, results, stats and admin commands, run as a PyBall plugin.

mod api;
mod bot;
mod callbacks;
mod callups;
mod commands;
mod config;
#[cfg(test)]
mod contract;
mod dates;
mod formatters;
mod fuzzy;
mod sort;
mod state;
#[cfg(test)]
mod testing;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use pyball_client::plugin::{load_event_id, save_event_id};
use pyball_client::{Api, Frame, Messages};

use crate::api::{EVENTS, SETTINGS};
use crate::bot::{API_URL, Bot};
use crate::callups::Callups;
use crate::commands::{handle_update, register_commands};
use crate::config::Config;
use crate::formatters::{Formatter, TABLES};

fn main() {
    // A panic in either thread ends the plugin; PyBall starts it again.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("error: {info}");
        std::process::exit(1);
    }));
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

/// Poll Telegram for commands and buttons while following PyBall's event stream, forever.
///
/// Any error of the event stream ends the process without remembering the event it failed
/// on; PyBall starts the plugin again, and it handles that event then.
fn run() -> Result<()> {
    let cfg = Config::load(Path::new("config.toml"))?;
    let api = Api::new(&cfg.api_url, &cfg.api_token);
    let settings = api.call(&SETTINGS, "")?;
    let messages = Messages::load(TABLES, &settings.locale, &cfg.data_dir.join("lang"));
    let fmt = Formatter {
        messages,
        date_format: settings.display_date_format,
        locale: dates::locale_of(&settings.locale),
    };
    let bot = Bot::new(API_URL, &cfg.bot_token);
    let username = bot.username()?;
    let callups = Arc::new(Callups::new(bot, api, cfg, fmt));
    register_commands(&callups)?;

    let polling = Arc::clone(&callups);
    std::thread::spawn(move || poll(&polling, &username));
    println!("Polling Telegram; following PyBall's events");
    follow_events(&callups)
}

/// Handle every update Telegram sends, one at a time; a failed update is logged and skipped.
fn poll(callups: &Callups, username: &str) {
    let mut offset = 0;
    loop {
        let updates = match callups.bot.get_updates(offset) {
            Ok(updates) => updates,
            Err(error) => {
                eprintln!("error: Could not poll Telegram: {error:#}");
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
        };
        for update in updates {
            offset = update.update_id + 1;
            let _turn = callups.turn.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(error) = handle_update(callups, username, &update) {
                eprintln!(
                    "error: Could not handle update {}: {error:#}",
                    update.update_id
                );
            }
        }
    }
}

/// Handle every event after the last one handled, reconnecting when the stream ends.
///
/// With no event handled yet, it starts with the next one: replaying the whole log would
/// post every callup in history again.
fn follow_events(callups: &Callups) -> Result<()> {
    let id_file = callups.config.event_id_file();
    loop {
        let mut stream = callups.api.events(&EVENTS, load_event_id(&id_file)?)?;
        while let Some(frame) = stream.next_frame()? {
            if let Frame::Event(event) = frame {
                let _turn = callups.turn.lock().unwrap_or_else(|e| e.into_inner());
                callups.handle(&event)?;
                save_event_id(&id_file, event.id)?;
            }
        }
        println!("PyBall closed the event stream; reconnecting.");
        std::thread::sleep(Duration::from_secs(1));
    }
}
