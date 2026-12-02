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

//! The contract suite: one module per area, each behind the Cargo feature of that name.

// `core` would shadow the core crate: its module is `basics`.
#[cfg(feature = "core")]
mod basics;

#[cfg(feature = "players")]
mod players;

#[cfg(feature = "meetups")]
mod meetups;

#[cfg(feature = "meetups")]
mod meetups_page;

#[cfg(feature = "teams")]
mod teams;

#[cfg(feature = "teams")]
mod teams_page;

#[cfg(feature = "matches")]
mod matches;

#[cfg(feature = "matches")]
mod matches_page;

#[cfg(feature = "stats")]
mod stats;

#[cfg(feature = "events")]
mod events;

#[cfg(feature = "plugins")]
mod plugins;

#[cfg(feature = "alerts")]
mod alerts;

#[cfg(feature = "pages")]
mod pages;
