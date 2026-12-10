//! Confusable skeletons in the style of UTS #39, from the tables in UTN #61.

use std::sync::LazyLock;

use crate::fold::{fold, settle, FoldOptions};

/// (source, target), longest source first.
static TABLE: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    let mut rows: Vec<(String, String)> = include_str!("../data/confusables.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("source_hex") && !l.trim().is_empty())
        .map(|l| {
            let mut cols = l.split('\t');
            (
                parse_hex(cols.next().unwrap()),
                parse_hex(cols.next().unwrap()),
            )
        })
        .collect();
    rows.sort_by_key(|(source, _)| std::cmp::Reverse(source.chars().count()));
    rows
});

fn parse_hex(codes: &str) -> String {
    codes
        .split_whitespace()
        .map(|h| char::from_u32(u32::from_str_radix(h, 16).unwrap()).unwrap())
        .collect()
}

fn replace_once(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        match TABLE
            .iter()
            .find(|(source, _)| rest.starts_with(source.as_str()))
        {
            Some((source, target)) => {
                out.push_str(target);
                rest = &rest[source.len()..];
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

/// The skeleton of `text`: confusable texts share a skeleton. Folds, applies UTN #61's
/// confusable table and renormalizes until nothing changes, then maps Khmer digits to ASCII.
pub fn skeleton(text: &str) -> String {
    let mut s = fold(text, FoldOptions::default());
    // Each pass only shortens or rewrites toward targets; the cap guards against a cycle.
    for _ in 0..16 {
        let next = settle(&replace_once(&s));
        if next == s {
            break;
        }
        s = next;
    }
    s.chars()
        .map(|c| match c {
            '\u{17E0}'..='\u{17E9}' => char::from(b'0' + (c as u32 - 0x17E0) as u8),
            _ => c,
        })
        .collect()
}

/// Whether `a` and `b` could be mistaken for each other.
pub fn confusable(a: &str, b: &str) -> bool {
    skeleton(a) == skeleton(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookalikes() {
        assert!(confusable("ទ្ប", "ឡ"));
        assert!(confusable("ឪ", "ឱ"));
        assert!(!confusable("ក", "ខ"));
    }

    #[test]
    fn shifter_series_lookalikes() {
        assert!(confusable("ស៉ី", "ស៊ី"));
    }

    #[test]
    fn rows_in_normalized_order_are_live() {
        assert!(confusable("កៀ", "កេ្យ"));
        assert!(confusable("ពា្ញ", "ញ"));
    }

    #[test]
    fn lunar_digit_row_applies_before_ascii_digits() {
        assert!(confusable("\u{17E8}\u{17D3}", "\u{19E0}"));
    }

    #[test]
    fn skeleton_output_is_normalized() {
        let s = skeleton("ឫ\u{17CC}");
        assert_eq!(crate::normalize(&s), s);
    }

    #[test]
    fn skeleton_is_stable_where_normalize_is_not() {
        for x in ["\u{17A4}\u{17BB}\u{17BE}", "ក\u{17C1}\u{17BB}\u{17B7}"] {
            let s = skeleton(x);
            assert_eq!(skeleton(&s), s, "{x:?}");
        }
    }

    #[test]
    fn every_table_row_is_confusable() {
        let mut dead = Vec::new();
        for (source, target) in TABLE.iter() {
            let (a, b) = (format!("ស{source}"), format!("ស{target}"));
            if !confusable(&a, &b) {
                dead.push(format!("{source:?} -> {target:?}"));
            }
        }
        assert!(dead.is_empty(), "rows that never apply: {dead:?}");
    }
}
