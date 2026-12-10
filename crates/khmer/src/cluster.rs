use crate::category::{category, Category};

/// A Khmer syllable, or a single character that is not part of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cluster<'a> {
    pub text: &'a str,
    /// Byte offset of `text` in the input.
    pub start: usize,
    /// True when the cluster starts with a base.
    pub syllable: bool,
}

/// Iterator over the clusters of a text; see [`clusters`].
#[derive(Clone, Debug)]
pub struct Clusters<'a> {
    text: &'a str,
    pos: usize,
    prev: Option<(char, Category)>,
}

/// Splits `text` into syllables the way the reference scans for them: a syllable starts at a
/// base and runs while the following categories rank above `Base`.
pub fn clusters(text: &str) -> Clusters<'_> {
    Clusters {
        text,
        pos: 0,
        prev: None,
    }
}

/// The reference's re-categorization: a base or coeng after U+200D or U+17D2 takes the
/// previous character's (re-categorized) category.
fn recategorize(prev: Option<(char, Category)>, c: char) -> Category {
    let cat = category(c);
    match prev {
        Some(('\u{200D}' | '\u{17D2}', prev_cat))
            if matches!(cat, Category::Base | Category::Coeng) =>
        {
            prev_cat
        }
        _ => cat,
    }
}

/// Every char with its byte offset and re-categorized category.
#[allow(dead_code)] // used by normalize (Task 4)
pub(crate) fn categories(text: &str) -> Vec<(usize, char, Category)> {
    let mut prev = None;
    text.char_indices()
        .map(|(i, c)| {
            let cat = recategorize(prev, c);
            prev = Some((c, cat));
            (i, c, cat)
        })
        .collect()
}

impl<'a> Iterator for Clusters<'a> {
    type Item = Cluster<'a>;

    fn next(&mut self) -> Option<Cluster<'a>> {
        let start = self.pos;
        let mut chars = self.text[start..].chars();
        let first = chars.next()?;
        let cat = recategorize(self.prev, first);
        self.prev = Some((first, cat));
        let mut end = start + first.len_utf8();
        let syllable = cat == Category::Base;
        if syllable {
            for c in chars {
                let cat = recategorize(self.prev, c);
                if cat <= Category::Base {
                    break;
                }
                self.prev = Some((c, cat));
                end += c.len_utf8();
            }
        }
        self.pos = end;
        Some(Cluster {
            text: &self.text[start..end],
            start,
            syllable,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(s: &str) -> Vec<(&str, bool)> {
        clusters(s).map(|c| (c.text, c.syllable)).collect()
    }

    #[test]
    fn word() {
        assert_eq!(parts("ខ្មែរ"), vec![("ខ្មែ", true), ("រ", true)]);
    }

    #[test]
    fn mixed() {
        assert_eq!(parts("a ក"), vec![("a", false), (" ", false), ("ក", true)]);
    }

    #[test]
    fn leading_mark() {
        assert_eq!(parts("ាក"), vec![("ា", false), ("ក", true)]);
    }

    #[test]
    fn coeng_consonant_joins() {
        assert_eq!(parts("ស្ត្រី"), vec![("ស្ត្រី", true)]);
    }

    #[test]
    fn covers_input() {
        let s = "Hi ខ្មែរ\u{200B}ភាសា 👋";
        assert_eq!(clusters(s).map(|c| c.text).collect::<String>(), s);
    }

    #[test]
    fn starts_are_offsets() {
        let s = "aខ";
        assert!(clusters(s).all(|c| &s[c.start..c.start + c.text.len()] == c.text));
    }

    #[test]
    fn base_after_zwj_takes_its_category() {
        let cats: Vec<Category> = categories("\u{200D}\u{17D2}ក")
            .iter()
            .map(|t| t.2)
            .collect();
        assert_eq!(cats, vec![Category::ZwjCoeng; 3]);
    }
}
