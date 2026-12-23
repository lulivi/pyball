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

//! The PyBall core: `config.toml`, the `data/` files and the HTTP server.

pub mod alerts;
pub mod api;
pub mod archive;
pub mod backup;
pub mod config;
pub mod data;
pub mod events;
pub mod matches;
pub mod meetups;
pub mod messages;
pub mod pages;
pub mod players;
pub mod plugins;
pub mod schema;
pub mod server;
pub mod settings;
pub mod signup;
pub mod stats;
pub mod teams;
pub mod web;

/// The release this binary was built for, from `PYBALL_VERSION` at build time.
pub const VERSION: &str = match option_env!("PYBALL_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};
