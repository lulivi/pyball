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

// ponytail: modules are wired into `main` as the rewrite lands.
#![allow(dead_code)]

mod api;
mod bot;
mod callbacks;
mod callups;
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

use anyhow::Result;

use crate::config::Config;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

/// Load the settings and stop: the bot itself comes in later steps.
fn run() -> Result<()> {
    Config::load(Path::new("config.toml"))?;
    Ok(())
}
