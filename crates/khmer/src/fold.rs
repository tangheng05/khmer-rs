//! Search keys: text that should match folds to the same string. Not for display.

use crate::normalize;

/// Options for [`fold`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FoldOptions {
    /// Map Khmer digits ០–៩ to ASCII 0–9.
    pub ascii_digits: bool,
}

/// Normalizes until the text stops changing. The reference's `normalize` is not idempotent on
/// a few inputs (docs/research.md, "Upstream questions"); a search key must be.
pub(crate) fn settle(text: &str) -> String {
    let mut s = normalize(text);
    for _ in 0..8 {
        let next = normalize(&s);
        if next == s {
            break;
        }
        s = next;
    }
    s
}

/// Builds a search key: normalizes, replaces deprecated characters, removes invisible
/// characters, optionally maps Khmer digits to ASCII, and normalizes again, because a removed or
/// replaced character can change how syllables are found.
pub fn fold(text: &str, options: FoldOptions) -> String {
    let mut out = String::with_capacity(text.len());
    for c in settle(text).chars() {
        match c {
            '\u{17A3}' => out.push('\u{17A2}'),
            '\u{17A4}' => out.push_str("\u{17A2}\u{17B6}"),
            '\u{17D8}' => out.push_str("\u{17D4}\u{179B}\u{17D4}"),
            '\u{17B4}' | '\u{17B5}' | '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{00AD}' => {}
            '\u{17E0}'..='\u{17E9}' if options.ascii_digits => {
                out.push(char::from(b'0' + (c as u32 - 0x17E0) as u8))
            }
            _ => out.push(c),
        }
    }
    settle(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_removes_invisibles() {
        assert_eq!(fold("ខ្មែរ\u{200B}ភាសា", FoldOptions::default()), "ខ្មែរភាសា");
    }

    #[test]
    fn fold_deprecated() {
        assert_eq!(fold("\u{17A3}", FoldOptions::default()), "\u{17A2}");
    }

    #[test]
    fn fold_digits() {
        assert_eq!(fold("១២៣", FoldOptions { ascii_digits: true }), "123");
    }

    #[test]
    fn coeng_da_and_ta_fold_together() {
        assert_eq!(
            fold("ស្ដី", FoldOptions::default()),
            fold("ស្តី", FoldOptions::default())
        );
    }

    #[test]
    fn fold_output_is_normalized() {
        for x in ["\u{200D}កា\u{17B7}", "\u{17A3}\u{17B6}\u{17D2}ក"] {
            let f = fold(x, FoldOptions::default());
            assert_eq!(normalize(&f), f, "{x:?}");
        }
    }

    #[test]
    fn fold_is_stable_where_normalize_is_not() {
        for x in [
            "\u{17A4}\u{17BB}\u{17BE}",
            "ក\u{17C1}\u{17B8}\u{17B6}ក",
            "ក\u{17D2}\u{200C}ដ",
        ] {
            let f = fold(x, FoldOptions::default());
            assert_eq!(fold(&f, FoldOptions::default()), f, "{x:?}");
            assert_eq!(fold(&normalize(x), FoldOptions::default()), f, "{x:?}");
        }
    }
}
