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

//! Finding a player by a partial or misspelt name: an exact match ignoring case, else the
//! close names of difflib's `get_close_matches`, ported exactly so the same text picks the
//! same player as the core's.

use std::collections::HashMap;

/// The most close names considered.
const CLOSE_MATCHES: usize = 3;
/// How close a name must be to be considered, from 0 to 1.
const CUTOFF: f64 = 0.6;

/// The index in `names` of the one name `query` is, or is the closest to; `None` when
/// the query is empty, no name matches or more than one does.
pub fn match_name(query: &str, names: &[&str]) -> Option<usize> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }
    let lowered: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
    let mut matches: Vec<usize> = (0..names.len()).filter(|i| lowered[*i] == query).collect();
    if matches.is_empty() {
        let close = close_matches(&query, &lowered);
        matches = (0..names.len())
            .filter(|i| close.contains(&&lowered[*i]))
            .collect();
    }
    match matches[..] {
        [one] => Some(one),
        _ => None,
    }
}

/// difflib's `SequenceMatcher(None, a, b).ratio()`: twice the matched characters over the
/// total, by Unicode code points.
fn ratio(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let total = a.len() + b.len();
    if total == 0 {
        return 1.0;
    }
    2.0 * matched(&a, &b) as f64 / total as f64
}

/// difflib's `get_close_matches(word, possibilities, n=3, cutoff=0.6)`: the closest
/// possibilities, ties broken by the greater string.
fn close_matches<'a>(word: &str, possibilities: &'a [String]) -> Vec<&'a String> {
    let mut scored: Vec<(f64, &String)> = possibilities
        .iter()
        .map(|p| (ratio(p, word), p))
        .filter(|(score, _)| *score >= CUTOFF)
        .collect();
    scored.sort_by(|x, y| y.0.total_cmp(&x.0).then_with(|| y.1.cmp(x.1)));
    scored
        .into_iter()
        .take(CLOSE_MATCHES)
        .map(|(_, p)| p)
        .collect()
}

/// The size of all of `get_matching_blocks()` together.
fn matched(a: &[char], b: &[char]) -> usize {
    let b2j = positions(b);
    let mut total = 0;
    let mut queue = vec![(0, a.len(), 0, b.len())];
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = longest_match(a, b, &b2j, (alo, ahi, blo, bhi));
        if k > 0 {
            total += k;
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    total
}

/// Where each character of `b` is, with difflib's autojunk: in a `b` of 200 or more, a
/// character found more than `len / 100 + 1` times is left out.
fn positions(b: &[char]) -> HashMap<char, Vec<usize>> {
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (j, c) in b.iter().enumerate() {
        b2j.entry(*c).or_default().push(j);
    }
    if b.len() >= 200 {
        let most = b.len() / 100 + 1;
        b2j.retain(|_, js| js.len() <= most);
    }
    b2j
}

/// difflib's `find_longest_match` with no junk: the earliest longest block of `a[alo..ahi]`
/// in `b[blo..bhi]`, as `(i, j, size)`.
fn longest_match(
    a: &[char],
    b: &[char],
    b2j: &HashMap<char, Vec<usize>>,
    (alo, ahi, blo, bhi): (usize, usize, usize, usize),
) -> (usize, usize, usize) {
    let (mut besti, mut bestj, mut best) = (alo, blo, 0);
    let mut j2len: HashMap<usize, usize> = HashMap::new();
    for (i, c) in a.iter().enumerate().take(ahi).skip(alo) {
        let mut next = HashMap::new();
        for &j in b2j.get(c).into_iter().flatten() {
            if j < blo {
                continue;
            }
            if j >= bhi {
                break;
            }
            let k = j.checked_sub(1).and_then(|p| j2len.get(&p)).unwrap_or(&0) + 1;
            next.insert(j, k);
            if k > best {
                (besti, bestj, best) = (i + 1 - k, j + 1 - k, k);
            }
        }
        j2len = next;
    }
    // Characters autojunk left out of `b2j` still extend a block on either side.
    while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
        (besti, bestj, best) = (besti - 1, bestj - 1, best + 1);
    }
    while besti + best < ahi && bestj + best < bhi && a[besti + best] == b[bestj + best] {
        best += 1;
    }
    (besti, bestj, best)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 10] = [
        "Álvaro",
        "Bruno",
        "Carlos",
        "Carla",
        "José Núñez",
        "Javi",
        "Juan Carlos",
        "Marcos",
        "Marco",
        "Nico",
    ];

    /// Each query, and the name the core's port (checked against difflib) picks for it.
    #[test]
    fn queries_match_what_difflib_matches() {
        for (query, expected) in [
            ("álvaro", Some("Álvaro")),
            ("  BRUNO ", Some("Bruno")),
            ("alvaro", Some("Álvaro")),
            ("jose nunez", Some("José Núñez")),
            ("nicolás", Some("Nico")),
            ("Javier", Some("Javi")),
            ("carlo", None),
            ("Carl", None),
            ("marc", None),
            ("Marcoss", None),
            ("juan", None),
            ("zzz", None),
            ("   ", None),
        ] {
            let got = match_name(query, &NAMES).map(|i| NAMES[i]);
            assert_eq!(got, expected, "{query:?}");
        }
    }

    #[test]
    fn ratios_are_difflibs_to_the_bit() {
        for (a, b, expected) in [
            ("abcd".to_owned(), "bcde".to_owned(), 0.75),
            ("álvaro".into(), "alvaro".into(), 0.8333333333333334),
            ("juan carlos".into(), "carlos".into(), 0.7058823529411765),
            (String::new(), String::new(), 1.0),
            ("a".into(), String::new(), 0.0),
            ("abxcd".repeat(50), "abcd".repeat(60), 0.00816326530612245),
            ("x".repeat(300), "x".repeat(250) + "y", 0.9074410163339383),
        ] {
            assert_eq!(ratio(&a, &b), expected, "{a:.20} / {b:.20}");
        }
    }
}
