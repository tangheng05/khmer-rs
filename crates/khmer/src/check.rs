//! Port of `khtest` from the UTN #61 reference implementation.
//!
//! Copyright (c) 2021-2024, SIL Global. Licensed under the MIT license:
//! https://opensource.org/licenses/MIT. Ported to Rust for khmer-rs.

use std::ops::Range;

use fancy_regex::Regex;

use crate::patterns::{TESTSYL, TESTSYLX};
use crate::Lang;

/// A problem found by [`check`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Byte range in the input.
    pub range: Range<usize>,
    pub kind: ProblemKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// Marks with no base to attach to; a dotted circle would show.
    MissingBase,
    /// A character that can't appear here.
    Invalid,
    /// A deprecated character (accepted by the reference, reported by khmer-rs).
    Deprecated(char),
}

const DOTTED_CIRCLE: &str = "\u{25CC}";

/// Checks `text` against the UTN #61 encoding structure the way the reference's `khtest` does.
pub fn check(text: &str, lang: Lang) -> Vec<Problem> {
    let syl: &Regex = match lang {
        Lang::Km => &TESTSYL,
        Lang::Xhm => &TESTSYLX,
    };
    let mut problems = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        if let Some(end) = can_start(rest)
            .then(|| match_windowed(syl, "", rest))
            .flatten()
        {
            let matched = &rest[..end];
            let mut chars = matched.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                if matches!(
                    c,
                    '\u{17A3}' | '\u{17A4}' | '\u{17B4}' | '\u{17B5}' | '\u{17D8}'
                ) {
                    problems.push(Problem {
                        range: pos..pos + end,
                        kind: ProblemKind::Deprecated(c),
                    });
                }
            }
            pos += end;
            continue;
        }
        match match_windowed(syl, DOTTED_CIRCLE, rest) {
            Some(end) if end > DOTTED_CIRCLE.len() => {
                let end = end - DOTTED_CIRCLE.len();
                problems.push(Problem {
                    range: pos..pos + end,
                    kind: ProblemKind::MissingBase,
                });
                pos += end;
            }
            _ => {
                let len = rest.chars().next().map_or(1, char::len_utf8);
                problems.push(Problem {
                    range: pos..pos + len,
                    kind: ProblemKind::Invalid,
                });
                pos += len;
            }
        }
    }
    problems
}

/// Matches `prefix` + `rest` and returns the end of the match. Whether a match exists depends
/// only on the first char, and every part of a syllable is short except a Middle Khmer final
/// coeng run (`FCOENG`, the pattern's last part), so only a window of `rest` is searched and a
/// match that reaches the window's edge is extended over `17D2 NonRo` pairs, as the greedy `+`
/// would.
fn match_windowed(syl: &Regex, prefix: &str, rest: &str) -> Option<usize> {
    const WINDOW: usize = 64;
    let Some((cut, _)) = rest.char_indices().nth(WINDOW) else {
        return match_prefixed(syl, prefix, rest);
    };
    let end = match_prefixed(syl, prefix, &rest[..cut])?;
    if end + 32 < prefix.len() + cut {
        return Some(end);
    }
    let mut pos = end - prefix.len();
    while let Some(pair) = coeng_pair(&rest[pos..]) {
        pos += pair;
    }
    Some(prefix.len() + pos)
}

/// Byte length of `17D2 NonRo` at the start of `s`.
fn coeng_pair(s: &str) -> Option<usize> {
    let mut chars = s.chars();
    let non_ro = |c: char| matches!(c, '\u{1780}'..='\u{1799}' | '\u{179B}'..='\u{17A2}' | '\u{17A5}'..='\u{17B3}');
    (chars.next() == Some('\u{17D2}') && chars.next().is_some_and(non_ro)).then_some(6)
}

fn match_prefixed(syl: &Regex, prefix: &str, text: &str) -> Option<usize> {
    match prefix {
        "" => match_end(syl, text),
        _ => match_end(syl, &format!("{prefix}{text}")),
    }
}

/// Whether the syllable pattern can match at the start of `rest`: every alternative begins
/// with a base, a deprecated character or a character outside U+1780–U+17D2.
fn can_start(rest: &str) -> bool {
    rest.chars().next().is_some_and(|c| {
        crate::category(c) == crate::Category::Base
            || matches!(
                c,
                '\u{17A3}' | '\u{17A4}' | '\u{17B4}' | '\u{17B5}' | '\u{25CC}'
            )
            || !('\u{1780}'..='\u{17D2}').contains(&c)
    })
}

/// The pattern is `^(...)`, so the whole match is group 1.
fn match_end(syl: &Regex, text: &str) -> Option<usize> {
    // Inputs are at most a window long, so the engine's limits are never reached.
    syl.find(text).ok().flatten().map(|m| m.end())
}

/// Renders problems the way `khtest` does: `◌` before marks with no base and `!c!` around
/// invalid characters. `None` when there are no such problems.
pub fn mark(text: &str, problems: &[Problem]) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut pos = 0;
    let mut any = false;
    for p in problems {
        match p.kind {
            ProblemKind::MissingBase => {
                out.push_str(&text[pos..p.range.start]);
                out.push_str(DOTTED_CIRCLE);
                out.push_str(&text[p.range.clone()]);
            }
            ProblemKind::Invalid => {
                out.push_str(&text[pos..p.range.start]);
                out.push('!');
                out.push_str(&text[p.range.clone()]);
                out.push('!');
            }
            _ => continue,
        }
        any = true;
        pos = p.range.end;
    }
    out.push_str(&text[pos..]);
    any.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize;

    #[test]
    fn valid() {
        assert!(check("ខ្មែរ ភាសា abc", Lang::Km).is_empty());
    }

    #[test]
    fn leading_vowel() {
        assert_eq!(check("ា", Lang::Km)[0].kind, ProblemKind::MissingBase);
    }

    #[test]
    fn unnormalized_order_fails() {
        assert!(!check("ខែ្មរ", Lang::Km).is_empty());
        assert!(check(&normalize("ខែ្មរ"), Lang::Km).is_empty());
    }

    #[test]
    fn deprecated() {
        assert_eq!(
            check("ឣ", Lang::Km)[0].kind,
            ProblemKind::Deprecated('\u{17A3}')
        );
    }

    #[test]
    fn spans_slice_input() {
        let s = "a ា ខែ្មរ";
        for p in check(s, Lang::Km) {
            assert!(s.is_char_boundary(p.range.start) && s.is_char_boundary(p.range.end));
        }
    }

    #[test]
    fn marks_like_khtest() {
        let s = "ខែ្មរ";
        assert_eq!(mark(s, &check(s, Lang::Km)).as_deref(), Some("ខែ◌្មរ"));
        assert_eq!(mark("ខ្មែរ", &check("ខ្មែរ", Lang::Km)), None);
    }

    #[test]
    fn huge_invalid_run_is_fast() {
        let s = "\u{17D2}".repeat(100_000);
        let t = std::time::Instant::now();
        let problems = check(&s, Lang::Km);
        assert!(t.elapsed().as_secs_f32() < 1.0);
        assert!(!problems.is_empty());
    }

    #[test]
    fn long_final_coeng_run_does_not_panic() {
        let s = format!(
            "\u{1780}\u{17B6}\u{200D}{}",
            "\u{17D2}\u{1780}".repeat(1_000_010)
        );
        assert!(check(&s, Lang::Xhm).is_empty());
    }

    #[test]
    fn many_long_final_coengs_are_fast() {
        for start in ["\u{1780}\u{17B6}", "\u{17B6}"] {
            let syllable = format!("{start}\u{200D}{}", "\u{17D2}\u{1780}".repeat(28));
            let s = syllable.repeat(40_000);
            let t = std::time::Instant::now();
            let _ = check(&s, Lang::Xhm);
            assert!(t.elapsed().as_secs_f32() < 1.0, "{start:?}");
        }
    }
}
