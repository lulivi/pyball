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

//! The stats image: a 390 px wide card drawn as SVG and rasterized at 3×, so 1170 px
//! wide, as tall as its content. Its text is Noto Sans, bundled; the emoji of its section
//! titles come from the system's fonts when one has them.

use std::fmt::Write;
use std::sync::{Arc, LazyLock};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, fontdb};

use crate::messages::Messages;
use crate::stats::{Line, Pair, Report, Scope};

/// The card's width, in CSS pixels as the layout counts them.
const WIDTH: f32 = 390.0;
/// Device pixels per CSS pixel.
const SCALE: f32 = 3.0;
/// The margin around the panels.
const PAD: f32 = 20.0;
/// The width inside the margins.
const INNER: f32 = WIDTH - 2.0 * PAD;
/// The card's background.
const BACKGROUND: &str = "#0f0f1a";
/// The panels' background.
const PANEL: &str = "#0f0f20";
/// The color of secondary text.
const MUTED: &str = "#6c6c9a";
/// The color of the highlights.
const GOLD: &str = "#ffd166";
/// The font family of every text.
const FONT: &str = "Noto Sans, sans-serif";

/// Noto Sans, then whatever the system has, for the emoji.
static FONTS: LazyLock<Arc<fontdb::Database>> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    db.load_font_data(include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/fonts/NotoSans-Bold.ttf").to_vec());
    db.load_system_fonts();
    db.set_sans_serif_family("Noto Sans");
    Arc::new(db)
});

/// The texts of the image in the club's language.
struct Labels {
    /// The card's title for this season's stats.
    season: String,
    /// The card's title for all-time stats.
    all_time: String,
    /// The standings panel's title.
    standings: String,
    /// The standings' column headers.
    columns: [String; 7],
    /// The goals panel's title.
    goals: String,
    /// The assists panel's title.
    assists: String,
    /// The chemistry panel's title.
    chemistry: String,
    /// The winning pairs panel's title.
    winning: String,
    /// What an empty panel shows.
    empty: String,
}

impl Labels {
    /// The labels in the language of `messages`.
    fn of(messages: &Messages) -> Self {
        let t = |key: &str| messages.t(&format!("stats.{key}"), &[]);
        Self {
            season: t("season"),
            all_time: t("all_time"),
            standings: t("standings"),
            columns: [
                "#".to_owned(),
                t("column.player"),
                t("column.played"),
                t("column.won"),
                t("column.drawn"),
                t("column.lost"),
                t("column.points"),
            ],
            goals: t("goals"),
            assists: t("assists"),
            chemistry: t("chemistry"),
            winning: t("winning"),
            empty: t("empty"),
        }
    }
}

/// The PNG of `scope` of `report`, its labels in the language of `messages`.
pub fn render(report: &Report, scope: Scope, messages: &Messages) -> Vec<u8> {
    let labels = &Labels::of(messages);
    let (svg, height) = svg(report, scope, labels);
    let options = usvg::Options {
        fontdb: FONTS.clone(),
        font_family: "Noto Sans".into(),
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(&svg, &options).expect("the stats SVG is valid");
    let (width, height) = ((WIDTH * SCALE) as u32, (height * SCALE).ceil() as u32);
    let mut pixmap = Pixmap::new(width, height).expect("a non-empty image");
    resvg::render(
        &tree,
        Transform::from_scale(SCALE, SCALE),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().expect("a PNG")
}

/// The SVG of the card and its height.
fn svg(report: &Report, scope: Scope, labels: &Labels) -> (String, f32) {
    let scoped = report.scoped(scope);
    let mut card = Card::default();
    let title = match scope {
        Scope::Season => &labels.season,
        Scope::AllTime => &labels.all_time,
    };
    card.text(
        WIDTH / 2.0,
        PAD + 14.0,
        13.0,
        900,
        "#fff",
        "middle",
        3.0,
        &title.to_uppercase(),
    );
    card.rect(PAD, PAD + 30.0, INNER, 2.0, 0.0, "#f72585");
    card.y = PAD + 50.0;
    if let Some(date) = report.latest_match_date {
        let date = date.format("%d/%m/%Y %H:%M").to_string();
        card.text(
            WIDTH / 2.0,
            card.y - 3.0,
            10.0,
            400,
            MUTED,
            "middle",
            0.0,
            &date,
        );
        card.y += 14.0;
    }

    let players: Vec<&Line> = scoped
        .players
        .iter()
        .filter(|p| p.counts.points() > 0)
        .take(10)
        .collect();
    card.section_title(PAD, &labels.standings, "#3a86ff", false);
    card.panel(
        PAD,
        INNER,
        "#3a86ff",
        standings_height(players.len()),
        |card, x, top| card.standings(x, top, &players, labels),
    );
    card.y += 16.0;

    let ranked = |value: fn(&Line) -> u32| -> Vec<(&Line, u32)> {
        let mut lines: Vec<(&Line, u32)> = scoped
            .players
            .iter()
            .map(|p| (p, value(p)))
            .filter(|(_, v)| *v > 0)
            .collect();
        lines.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
        lines.truncate(10);
        lines
    };
    let goals = ranked(|p| p.counts.goals);
    let assists = ranked(|p| p.counts.assists);
    let column = (INNER - 8.0) / 2.0;
    let rows = |n: usize| bars_height(n, 17.0);
    let height = rows(goals.len()).max(rows(assists.len()));
    let top = card.y;
    for (i, (label, color, gradient, lines, delta)) in [
        (
            &labels.goals,
            "#f72585",
            "goals",
            &goals,
            (|l: &Line| l.goals_delta) as fn(&Line) -> _,
        ),
        (
            &labels.assists,
            "#3a86ff",
            "assists",
            &assists,
            |l: &Line| l.assists_delta,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        card.y = top;
        let x = PAD + i as f32 * (column + 8.0);
        card.section_title(x, label, color, true);
        let bars: Vec<Bar> = lines
            .iter()
            .map(|(line, value)| Bar {
                trend: Some(delta(line)),
                name: line.name.clone(),
                value: *value,
            })
            .collect();
        card.panel(x, column, color, height, |card, x, top| {
            card.bars(
                x,
                top,
                column - 22.0,
                &bars,
                gradient,
                10.0,
                80.0,
                5.0,
                17.0,
                labels,
            )
        });
    }
    card.y += 16.0;

    for (label, color, gradient, pairs) in [
        (
            &labels.chemistry,
            "#06d6a0",
            "chemistry",
            &scoped.chemistry[..scoped.chemistry.len().min(5)],
        ),
        (&labels.winning, GOLD, "winning", &scoped.winning_pairs[..]),
    ] {
        let bars: Vec<Bar> = pairs.iter().map(pair_bar).collect();
        card.section_title(PAD, label, color, false);
        card.panel(
            PAD,
            INNER,
            color,
            bars_height(bars.len(), 18.0),
            |card, x, top| {
                card.bars(
                    x,
                    top,
                    INNER - 22.0,
                    &bars,
                    gradient,
                    11.0,
                    160.0,
                    8.0,
                    18.0,
                    labels,
                )
            },
        );
        card.y += 16.0;
    }
    let height = card.y - 16.0 + PAD + 7.0;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{height}\" \
         font-family=\"{FONT}\"><defs>{GRADIENTS}</defs>\
         <rect width=\"100%\" height=\"100%\" fill=\"{BACKGROUND}\"/>{}</svg>",
        card.out
    );
    (svg, height)
}

/// The SVG gradients the bars are filled with, one per chart.
const GRADIENTS: &str = concat!(
    r##"<linearGradient id="goals"><stop offset="0" stop-color="#f72585"/><stop offset="1" stop-color="#7209b7"/></linearGradient>"##,
    r##"<linearGradient id="assists"><stop offset="0" stop-color="#3a86ff"/><stop offset="1" stop-color="#4cc9f0"/></linearGradient>"##,
    r##"<linearGradient id="chemistry"><stop offset="0" stop-color="#06d6a0"/><stop offset="1" stop-color="#118ab2"/></linearGradient>"##,
    r##"<linearGradient id="winning"><stop offset="0" stop-color="#ffd166"/><stop offset="1" stop-color="#ef476f"/></linearGradient>"##,
);

/// One row of a bar chart: a name, a trend for a player's ranking, and the value.
struct Bar {
    /// The rank change for a player's bar, `None` for a pair's.
    trend: Option<Option<i64>>,
    /// The player's or pair's name.
    name: String,
    /// The value the bar shows.
    value: u32,
}

/// The bar of `pair`.
fn pair_bar(pair: &Pair) -> Bar {
    Bar {
        trend: None,
        name: format!("{} + {}", pair.a.1, pair.b.1),
        value: pair.count,
    }
}

/// The height of a standings panel's content: its header and `rows` rows, or "no data".
fn standings_height(rows: usize) -> f32 {
    17.0 + if rows == 0 { 31.0 } else { rows as f32 * 23.0 }
}

/// The height of a bar chart panel's content of `rows` rows of `step`, or "no data".
fn bars_height(rows: usize, step: f32) -> f32 {
    if rows == 0 {
        30.0
    } else {
        rows as f32 * step - (step - 12.0)
    }
}

/// The card being drawn: its SVG so far and the top of what comes next.
#[derive(Default)]
struct Card {
    /// The SVG so far.
    out: String,
    /// The top of what comes next.
    y: f32,
}

impl Card {
    /// Draw `text` at `x`, `y`.
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        weight: u32,
        fill: &str,
        anchor: &str,
        spacing: f32,
        text: &str,
    ) {
        let _ = write!(
            self.out,
            "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" font-weight=\"{weight}\" \
             fill=\"{fill}\" text-anchor=\"{anchor}\" letter-spacing=\"{spacing}\">{}</text>",
            escape(text)
        );
    }

    /// Draw a rectangle with rounded corners.
    #[allow(clippy::too_many_arguments)]
    fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, radius: f32, fill: &str) {
        let _ = write!(
            self.out,
            "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"{radius}\" \
             fill=\"{fill}\"/>"
        );
    }

    /// A section's title, uppercase in its color, after a dot in `dot` or its leading
    /// emoji, drawn with the system's emoji font when it has one: Noto, Segoe UI or Apple
    /// Color Emoji.
    fn section_title(&mut self, x: f32, title: &str, color: &str, dot: bool) {
        let mut x = x;
        let mut title = title;
        if dot {
            self.rect(x, self.y + 2.0, 9.0, 9.0, 2.0, color);
            x += 13.0;
        }
        if let Some((emoji, rest)) = title.split_once(' ')
            && !emoji.chars().any(char::is_alphanumeric)
        {
            let _ = write!(
                self.out,
                "<text x=\"{x}\" y=\"{}\" font-size=\"11\" \
                 font-family=\"Noto Color Emoji, Segoe UI Emoji, Apple Color Emoji, \
                 sans-serif\">{emoji}</text>",
                self.y + 10.5
            );
            (x, title) = (x + 17.0, rest);
        }
        self.text(
            x,
            self.y + 10.0,
            10.0,
            700,
            color,
            "start",
            1.5,
            &title.to_uppercase(),
        );
        self.y += 20.0;
    }

    /// A panel `width` wide with a left border in `color`, around `height` of content that
    /// `draw` draws from its left and top.
    fn panel(
        &mut self,
        x: f32,
        width: f32,
        color: &str,
        height: f32,
        draw: impl FnOnce(&mut Self, f32, f32),
    ) {
        let full = height + 16.0;
        self.rect(x, self.y, width, full, 6.0, color);
        self.rect(x + 2.0, self.y, width - 2.0, full, 6.0, PANEL);
        self.rect(x + 2.0, self.y, 6.0, full, 0.0, PANEL);
        draw(self, x + 12.0, self.y + 8.0);
        self.y += full;
    }

    /// The standings table: position, trend and name, then matches, wins, draws, losses
    /// and points.
    fn standings(&mut self, x: f32, top: f32, players: &[&Line], labels: &Labels) {
        let width = INNER - 22.0;
        // The centers of matches, wins, draws, losses and points, where the table's
        // automatic layout puts them.
        let columns: Vec<f32> = [164.0, 198.0, 229.0, 258.0, 300.0]
            .iter()
            .map(|offset| x + offset)
            .collect();
        let header = &labels.columns;
        self.text(
            x + 4.0,
            top + 9.0,
            9.0,
            400,
            MUTED,
            "start",
            1.0,
            &header[0],
        );
        self.text(
            x + 22.0,
            top + 9.0,
            9.0,
            400,
            MUTED,
            "start",
            1.0,
            &header[1].to_uppercase(),
        );
        for (i, column) in columns.iter().enumerate() {
            let fill = if i == 4 { GOLD } else { MUTED };
            self.text(
                *column,
                top + 9.0,
                9.0,
                400,
                fill,
                "middle",
                1.0,
                &header[i + 2].to_uppercase(),
            );
        }
        let mut y = top + 17.0;
        if players.is_empty() {
            self.text(
                x + width / 2.0,
                y + 19.0,
                11.0,
                400,
                MUTED,
                "middle",
                0.0,
                &labels.empty,
            );
        }
        for (i, line) in players.iter().enumerate() {
            if i % 2 == 0 {
                self.rect(x - 2.0, y, width + 4.0, 23.0, 0.0, "#141428");
            }
            self.rect(x - 2.0, y, width + 4.0, 1.0, 0.0, "#ffffff0d");
            let first = i == 0;
            let baseline = y + 15.5;
            let fill = if first { GOLD } else { MUTED };
            self.text(
                x + 4.0,
                baseline,
                11.0,
                400,
                fill,
                "start",
                0.0,
                &(i + 1).to_string(),
            );
            self.trend(x + 22.0, baseline - 4.0, line.points_delta);
            let name = clip(&line.name, columns[0] - 15.0 - (x + 32.0), 11.0);
            self.text(x + 32.0, baseline, 11.0, 400, "#fff", "start", 0.0, &name);
            let c = &line.counts;
            for (j, value) in [c.played, c.wins, c.draws, c.losses]
                .into_iter()
                .enumerate()
            {
                self.text(
                    columns[j],
                    baseline,
                    11.0,
                    400,
                    "#c0c0d0",
                    "middle",
                    0.0,
                    &value.to_string(),
                );
            }
            let fill = if first { GOLD } else { "#fff" };
            self.text(
                columns[4],
                baseline,
                11.0,
                700,
                fill,
                "middle",
                0.0,
                &c.points().to_string(),
            );
            y += 23.0;
        }
    }

    /// Bar rows: the name in `name_width`, a bar as long as its share of the largest value,
    /// and the value.
    #[allow(clippy::too_many_arguments)]
    fn bars(
        &mut self,
        x: f32,
        top: f32,
        width: f32,
        bars: &[Bar],
        gradient: &str,
        size: f32,
        name_width: f32,
        gap: f32,
        step: f32,
        labels: &Labels,
    ) {
        if bars.is_empty() {
            self.text(
                x + width / 2.0,
                top + 18.0,
                10.0,
                400,
                MUTED,
                "middle",
                0.0,
                &labels.empty,
            );
            return;
        }
        let max = bars.iter().map(|b| b.value).max().unwrap_or(1).max(1);
        let digits = max.to_string().len() as f32 * 7.0;
        let track = width - name_width - 2.0 * gap - digits;
        for (i, bar) in bars.iter().enumerate() {
            let y = top + i as f32 * step;
            let mut name_x = x;
            if let Some(trend) = bar.trend {
                self.trend(x, y + 6.5, trend);
                name_x += 10.0;
            }
            let name = clip(&bar.name, name_width - (name_x - x), size);
            self.text(name_x, y + 10.0, size, 400, "#d0d0e0", "start", 0.0, &name);
            let share = (bar.value * 100 / max) as f32 / 100.0;
            let length = (track * share).max(3.0);
            let left = x + name_width + gap;
            self.rect(
                left,
                y + 2.0,
                length,
                8.0,
                3.0,
                &format!("url(#{gradient})"),
            );
            let value = bar.value.to_string();
            self.text(x + width, y + 10.5, 11.0, 500, "#fff", "end", 0.0, &value);
        }
    }

    /// A rank change at `x`, centered on `y`: up for a newcomer or a climb, down for a
    /// drop, a dash when unchanged.
    fn trend(&mut self, x: f32, y: f32, delta: Option<i64>) {
        let triangle = |base: f32, tip: f32, fill: &str| {
            let (right, middle) = (x + 7.0, x + 3.5);
            format!("<path d=\"M{x} {base}L{right} {base}L{middle} {tip}Z\" fill=\"{fill}\"/>")
        };
        let _ = match delta {
            Some(d) if d < 0 => write!(self.out, "{}", triangle(y - 3.0, y + 3.0, "#e74c3c")),
            Some(0) => write!(
                self.out,
                "<rect x=\"{x}\" y=\"{}\" width=\"7\" height=\"1\" fill=\"{MUTED}\"/>",
                y - 0.5
            ),
            _ => write!(self.out, "{}", triangle(y + 3.0, y - 3.0, "#2ecc71")),
        };
    }
}

/// `text`, cut with an ellipsis to fit about `width` at font `size`.
fn clip(text: &str, width: f32, size: f32) -> String {
    let fits = (width / (size * 0.56)).floor() as usize;
    if text.chars().count() <= fits {
        return text.to_owned();
    }
    let kept: String = text.chars().take(fits.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// `text` with XML's special characters escaped.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::LegacyStats;
    use crate::stats::report;

    #[test]
    fn an_empty_club_still_draws_its_card() {
        let report = report(&[], &[], &LegacyStats::default(), None);
        let png = render(
            &report,
            Scope::Season,
            &Messages::load("es_ES.UTF-8", std::path::Path::new("none")),
        );
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    /// Temporary: draws the contract club's image, for CI to upload.
    #[test]
    fn dump_the_contract_clubs_image() {
        let club = concat!(env!("CARGO_MANIFEST_DIR"), "/../contract/fixtures/club");
        let data = crate::data::DataDir::new(club, 14);
        let report = report(
            &data.meetups().unwrap(),
            &data.players().unwrap(),
            &data.legacy_stats().unwrap(),
            None,
        );
        let messages = Messages::load("es_ES.UTF-8", std::path::Path::new("none"));
        let png = render(&report, Scope::Season, &messages);
        std::fs::write("stats.png", png).unwrap();
    }

    #[test]
    fn labels_follow_the_clubs_language() {
        let spanish = Labels::of(&Messages::load("es_ES.UTF-8", std::path::Path::new("none")));
        let english = Labels::of(&Messages::load("C.UTF-8", std::path::Path::new("none")));
        assert_eq!(
            (spanish.season.as_str(), spanish.columns[1].as_str()),
            ("Esta temporada", "Jugador")
        );
        assert_eq!(
            (english.season.as_str(), english.columns[1].as_str()),
            ("This season", "Player")
        );
    }

    #[test]
    fn names_are_cut_to_fit_and_escaped() {
        assert_eq!(clip("Ana", 80.0, 10.0), "Ana");
        assert_eq!(clip("Bartolomé de las Casas", 80.0, 10.0), "Bartolomé de…");
        assert_eq!(escape("A&B <C>"), "A&amp;B &lt;C&gt;");
    }
}
