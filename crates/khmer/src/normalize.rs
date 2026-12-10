//! Port of `khnormal`, the reference implementation of UTN #61.
//!
//! Copyright (c) 2021-2024, SIL Global. Licensed under the MIT license:
//! https://opensource.org/licenses/MIT. Ported to Rust for khmer-rs.

use std::ops::Range;

use fancy_regex::Regex;

use crate::category::Category;
use crate::cluster::categories;
use crate::patterns;
use crate::Lang;

/// Normalized text and what changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Normalized {
    pub text: String,
    pub changes: Vec<Change>,
}

/// One syllable that changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Byte range of the syllable in the input.
    pub range: Range<usize>,
    pub before: String,
    pub after: String,
    pub reasons: Vec<Reason>,
}

/// Why a syllable changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// Characters were put in the standard order.
    Reordered,
    /// Repeated invisible characters after a coeng were removed.
    InvisibleRemoved,
    /// A vowel sequence was replaced with its single-character equivalent.
    VowelSequence,
    /// Vowel -u before an upper vowel became a consonant shifter.
    ShifterFromU,
    /// Coeng ro was moved after the other coeng.
    CoengRoOrder,
    /// Coeng da became coeng ta.
    CoengDaToTa,
    /// Middle Khmer only: U+200D was inserted to mark a final coeng.
    FinalCoengMarked,
}

/// Normalizes Modern Khmer text.
pub fn normalize(text: &str) -> String {
    normalize_with(text, Lang::Km).text
}

/// Normalizes `text` and lists the syllables that changed.
pub fn normalize_with(text: &str, lang: Lang) -> Normalized {
    let (work, origin) = match lang {
        Lang::Km => (
            text.to_owned(),
            text.char_indices()
                .map(|(i, c)| i..i + c.len_utf8())
                .collect(),
        ),
        Lang::Xhm => mark_final_coengs(text),
    };
    let cats = categories(&work);
    let mut out = String::with_capacity(work.len());
    let mut changes = Vec::new();
    let mut i = 0;
    while i < cats.len() {
        if cats[i].2 != Category::Base {
            out.push(cats[i].1);
            let span: &Range<usize> = &origin[i];
            if span.is_empty() {
                changes.push(Change {
                    range: span.clone(),
                    before: String::new(),
                    after: cats[i].1.to_string(),
                    reasons: vec![Reason::FinalCoengMarked],
                });
            }
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < cats.len() && cats[j].2 > Category::Base {
            j += 1;
        }
        let syllable = &cats[i..j];
        let range = origin[i].start..origin[j - 1].end;
        let before = &text[range.clone()];
        let mut reasons = Vec::new();
        if origin[i..j].iter().any(Range::is_empty) {
            reasons.push(Reason::FinalCoengMarked);
        }
        let after = normalize_syllable(syllable, &mut reasons);
        out.push_str(&after);
        if after != before {
            changes.push(Change {
                range,
                before: before.to_owned(),
                after,
                reasons,
            });
        }
        i = j;
    }
    Normalized { text: out, changes }
}
/// The reference's Middle Khmer step: U+200D before every vowel followed by a coeng. Returns
/// the new text and, per char, its byte range in the input (empty for inserted chars).
fn mark_final_coengs(text: &str) -> (String, Vec<Range<usize>>) {
    let mut work = String::with_capacity(text.len());
    let mut origin = Vec::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if ('\u{17B6}'..='\u{17C5}').contains(&c) && matches!(chars.peek(), Some((_, '\u{17D2}'))) {
            work.push('\u{200D}');
            origin.push(i..i);
        }
        work.push(c);
        origin.push(i..i + c.len_utf8());
    }
    (work, origin)
}

fn normalize_syllable(syllable: &[(usize, char, Category)], reasons: &mut Vec<Reason>) -> String {
    let mut sorted = syllable.to_vec();
    sorted.sort_by_key(|t| t.2);
    if sorted != syllable {
        reasons.push(Reason::Reordered);
    }
    let mut s: String = sorted.iter().map(|t| t.1).collect();
    let rules: [(&Regex, &str, Reason); 9] = [
        (&patterns::INVISIBLES, "$1", Reason::InvisibleRemoved),
        (&patterns::EI_AA, "\u{17C4}\u{17B8}", Reason::VowelSequence),
        (&patterns::E_II, "\u{17BE}$1", Reason::VowelSequence),
        (&patterns::E_AA, "\u{17C4}$1", Reason::VowelSequence),
        (&patterns::OE_U, "$2$1", Reason::VowelSequence),
        (&patterns::STRONG_U, "${1}\u{17CA}", Reason::ShifterFromU),
        (&patterns::NSTRONG_U, "${1}\u{17C9}", Reason::ShifterFromU),
        (&patterns::COENG_RO, "$2$1", Reason::CoengRoOrder),
        (&patterns::COENG_DA, "${1}\u{178F}", Reason::CoengDaToTa),
    ];
    for (re, rep, reason) in rules {
        let next = re.replace_all(&s, rep);
        if next != s {
            s = next.into_owned();
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_word_unchanged() {
        assert_eq!(normalize("ខ្មែរ"), "ខ្មែរ");
    }

    #[test]
    fn vowel_before_coeng() {
        let n = normalize_with("ខែ្មរ", Lang::Km);
        assert_eq!(n.text, "ខ្មែរ");
        assert_eq!(n.changes[0].reasons, vec![Reason::Reordered]);
    }

    #[test]
    fn coeng_da_to_ta() {
        assert_eq!(normalize("ស្ដី"), "ស្តី");
    }

    #[test]
    fn mixed_text_untouched() {
        let s = "Hello ខ្មែរ 👋\r\n\tabc https://x.y";
        assert_eq!(normalize(s), s);
    }

    #[test]
    fn leading_marks_pass_through() {
        for s in ["ា", "្", "\u{200C}ក"] {
            assert_eq!(normalize(s), s);
        }
    }

    #[test]
    fn zwsp_kept() {
        assert_eq!(normalize("ខ្មែរ\u{200B}ភាសា"), "ខ្មែរ\u{200B}ភាសា");
    }

    #[test]
    fn never_longer() {
        let s = "ខែ្មរ ស្ដី ស៊ីស៊ី";
        assert!(normalize(s).chars().count() <= s.chars().count());
    }

    #[test]
    fn spans_slice_input() {
        let s = "a ខែ្មរ b ស្ដី";
        for c in normalize_with(s, Lang::Km).changes {
            assert_eq!(&s[c.range.clone()], c.before);
        }
    }

    #[test]
    fn huge_syllable_is_fast() {
        let s = format!("ក{}", "\u{17B6}\u{17BB}".repeat(50_000));
        let t = std::time::Instant::now();
        let _ = normalize(&s);
        assert!(t.elapsed().as_secs_f32() < 1.0);
    }

    #[test]
    fn huge_coeng_syllable_is_fast() {
        let s = format!("ក{}ុី", "\u{17D2}ក".repeat(100_000));
        let t = std::time::Instant::now();
        let _ = normalize(&s);
        assert!(t.elapsed().as_secs_f32() < 1.0);
    }

    #[test]
    fn xhm_spans_slice_input() {
        for s in ["a កា្ង", "ា្ង"] {
            let n = normalize_with(s, Lang::Xhm);
            assert!(!n.changes.is_empty());
            for c in n.changes {
                assert_eq!(&s[c.range.clone()], c.before);
                assert!(c.reasons.contains(&Reason::FinalCoengMarked));
            }
        }
    }
}
