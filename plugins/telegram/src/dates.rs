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

//! Dates: PyBall's, the ones in buttons and commands, and the ones shown to people.

use std::fmt::Write;
use std::str::FromStr;

use chrono::{Locale, NaiveDateTime};

/// The format of a meetup's date in the plugin API, `YYYY-MM-DDTHH:MM:SS`.
const API: &str = "%Y-%m-%dT%H:%M:%S";
/// The format of a meetup's date in a button, `YYYY-MM-DDTHH:MM`.
const STAMP: &str = "%Y-%m-%dT%H:%M";
/// The format of a date typed in a command, `YYYY-MM-DD HH:MM`.
pub const INPUT: &str = "%Y-%m-%d %H:%M";
/// The format of `display_date_format` when the club's is not one chrono can write.
const DEFAULT_DISPLAY: &str = "%Y-%m-%d %H:%M";

/// The meetup date `text` as PyBall sends it, `None` if it is not one.
pub fn parse_api(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, API).ok()
}

/// A meetup's date as a button carries it, to the minute.
pub fn stamp(api_date: &str) -> String {
    parse_api(api_date).map_or_else(|| api_date.to_owned(), |d| d.format(STAMP).to_string())
}

/// The date of a button's `stamp`, as PyBall writes it; seconds are accepted too.
pub fn from_stamp(text: &str) -> Option<String> {
    [STAMP, API]
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(text, format).ok())
        .map(|d| d.format(API).to_string())
}

/// The date typed in a command, `YYYY-MM-DD HH:MM`, as PyBall writes it.
pub fn from_input(text: &str) -> Option<String> {
    NaiveDateTime::parse_from_str(text.trim(), INPUT)
        .ok()
        .map(|d| d.format(API).to_string())
}

/// `date`, written for people in `format` with day and month names in `locale`'s language;
/// in the default format when `format` is not one chrono can write.
pub fn display(date: &str, format: &str, locale: Locale) -> String {
    let Some(date) = parse_api(date) else {
        return date.to_owned();
    };
    let mut out = String::new();
    if write!(out, "{}", date.and_utc().format_localized(format, locale)).is_err() {
        out = date.format(DEFAULT_DISPLAY).to_string();
    }
    out
}

/// The chrono locale of the club's `name`, such as `es_ES.UTF-8`: its exact locale, else its
/// language's main one (`es` for `es_AR`), else English.
pub fn locale_of(name: &str) -> Locale {
    let exact = name.split(['.', '@']).next().unwrap_or_default();
    let language = exact.split('_').next().unwrap_or_default();
    [
        exact.to_owned(),
        format!("{language}_{}", language.to_uppercase()),
    ]
    .iter()
    .find_map(|candidate| Locale::from_str(candidate).ok())
    .unwrap_or(Locale::POSIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_carry_the_date_to_the_minute() {
        assert_eq!(stamp("2026-11-25T20:00:00"), "2026-11-25T20:00");
        assert_eq!(
            from_stamp("2026-11-25T20:00").unwrap(),
            "2026-11-25T20:00:00"
        );
        assert_eq!(
            from_stamp("2026-11-25T20:00:00").unwrap(),
            "2026-11-25T20:00:00"
        );
        assert_eq!(from_stamp("tomorrow"), None);
    }

    #[test]
    fn commands_take_year_month_day_and_time() {
        assert_eq!(
            from_input(" 2026-11-25 20:00 ").unwrap(),
            "2026-11-25T20:00:00"
        );
        for bad in [
            "25/11/2026 20:00",
            "2026-11-25",
            "2026-11-25T20:00",
            "lunes 20:00",
        ] {
            assert_eq!(from_input(bad), None, "{bad}");
        }
    }

    #[test]
    fn writes_names_in_the_clubs_language() {
        let date = "2026-11-25T20:00:00";
        let format = "%A %d %B %Y %H:%M";
        assert_eq!(
            display(date, "%Y-%m-%d %H:%M", locale_of("C.UTF-8")),
            "2026-11-25 20:00"
        );
        assert_eq!(
            display(date, format, locale_of("es_ES.UTF-8")),
            "miércoles 25 noviembre 2026 20:00"
        );
        assert_eq!(
            display(date, format, locale_of("es_AR.UTF-8")),
            "miércoles 25 noviembre 2026 20:00"
        );
        assert_eq!(
            display(date, format, locale_of("es")),
            "miércoles 25 noviembre 2026 20:00"
        );
        assert_eq!(
            display(date, format, locale_of("en_US.UTF-8")),
            "Wednesday 25 November 2026 20:00"
        );
        assert_eq!(
            display(date, format, locale_of("xx_XX")),
            "Wednesday 25 November 2026 20:00"
        );
    }

    #[test]
    fn an_unwritable_format_falls_back_to_the_default() {
        assert_eq!(
            display("2026-11-25T20:00:00", "%Q", Locale::POSIX),
            "2026-11-25 20:00"
        );
    }
}
