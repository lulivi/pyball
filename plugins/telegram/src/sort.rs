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

//! Sorting names the way the club's language does.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

/// Sort `names` ignoring case and accents, `ñ` after `n` as Spanish does; names that only
/// differ in case or accents keep their codepoint order.
pub fn sort_names(names: &mut [String]) {
    names.sort_by_cached_key(|name| (key(name), name.clone()));
}

/// `name` lowercased with its accents removed, `ñ` kept after every `n…`: it becomes `n{`,
/// and `{` sorts after every letter.
fn key(name: &str) -> String {
    name.to_lowercase()
        .replace('ñ', "n{")
        .nfd()
        .filter(|c| canonical_combining_class(*c) == 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        sort_names(&mut names);
        names
    }

    #[test]
    fn ignores_case_and_accents() {
        assert_eq!(
            sorted(&["Zaira", "álvaro", "Bruno", "Alberto", "Élena", "ana"]),
            ["Alberto", "álvaro", "ana", "Bruno", "Élena", "Zaira"]
        );
    }

    #[test]
    fn puts_enye_after_n_and_before_o() {
        assert_eq!(
            sorted(&["Nuo", "Nuño", "Nunz", "Nuna", "Nuno", "Niño"]),
            ["Niño", "Nuna", "Nuno", "Nunz", "Nuño", "Nuo"]
        );
    }
}
