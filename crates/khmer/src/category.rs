/// Character category from UTN #61, in the order the reference sorts syllables by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Category {
    Other = 0,
    Base = 1,
    Robat = 2,
    Coeng = 3,
    Shift = 4,
    Zwnj = 5,
    VPre = 6,
    VBelow = 7,
    VAbove = 8,
    VPost = 9,
    Ms = 10,
    Mf = 11,
    ZwjCoeng = 12,
}

/// The category of `c`, as in the reference's `categories` table.
pub fn category(c: char) -> Category {
    use Category::*;
    match c {
        '\u{1780}'..='\u{17A2}' | '\u{17A5}'..='\u{17B3}' => Base,
        '\u{17B6}' => VPost,
        '\u{17B7}'..='\u{17BA}' => VAbove,
        '\u{17BB}'..='\u{17BD}' => VBelow,
        '\u{17BE}'..='\u{17C5}' => VPre,
        '\u{17C6}' | '\u{17CB}' | '\u{17CD}'..='\u{17D1}' | '\u{17D3}' | '\u{17DD}' => Ms,
        '\u{17C7}' | '\u{17C8}' => Mf,
        '\u{17C9}' | '\u{17CA}' => Shift,
        '\u{17CC}' => Robat,
        '\u{17D2}' => Coeng,
        '\u{200C}' => Zwnj,
        '\u{200D}' => ZwjCoeng,
        _ => Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases() {
        for c in ['\u{1780}', '\u{17A2}', '\u{17A5}', '\u{17B3}'] {
            assert_eq!(category(c), Category::Base)
        }
    }

    #[test]
    fn deprecated_are_other() {
        for c in ['\u{17A3}', '\u{17A4}', '\u{17B4}', '\u{17B5}'] {
            assert_eq!(category(c), Category::Other)
        }
    }

    #[test]
    fn marks() {
        assert_eq!(category('\u{17B6}'), Category::VPost);
        assert_eq!(category('\u{17B7}'), Category::VAbove);
        assert_eq!(category('\u{17BA}'), Category::VAbove);
        assert_eq!(category('\u{17BB}'), Category::VBelow);
        assert_eq!(category('\u{17BD}'), Category::VBelow);
        assert_eq!(category('\u{17BE}'), Category::VPre);
        assert_eq!(category('\u{17C5}'), Category::VPre);
        assert_eq!(category('\u{17C6}'), Category::Ms);
        assert_eq!(category('\u{17C7}'), Category::Mf);
        assert_eq!(category('\u{17C8}'), Category::Mf);
        assert_eq!(category('\u{17C9}'), Category::Shift);
        assert_eq!(category('\u{17CA}'), Category::Shift);
        assert_eq!(category('\u{17CB}'), Category::Ms);
        assert_eq!(category('\u{17CC}'), Category::Robat);
        assert_eq!(category('\u{17CD}'), Category::Ms);
        assert_eq!(category('\u{17D1}'), Category::Ms);
        assert_eq!(category('\u{17D2}'), Category::Coeng);
        assert_eq!(category('\u{17D3}'), Category::Ms);
        assert_eq!(category('\u{17D4}'), Category::Other);
        assert_eq!(category('\u{17DC}'), Category::Other);
        assert_eq!(category('\u{17DD}'), Category::Ms);
    }

    #[test]
    fn joiners_and_others() {
        assert_eq!(category('\u{200C}'), Category::Zwnj);
        assert_eq!(category('\u{200D}'), Category::ZwjCoeng);
        for c in ['a', '\u{200B}', '\u{17E0}', '\u{19E0}', '😀'] {
            assert_eq!(category(c), Category::Other)
        }
    }

    #[test]
    fn matches_reference_table() {
        use Category::*;
        let runs = [
            (Base, 35),
            (Other, 2),
            (Base, 15),
            (Other, 2),
            (VPost, 1),
            (VAbove, 4),
            (VBelow, 3),
            (VPre, 8),
            (Ms, 1),
            (Mf, 2),
            (Shift, 2),
            (Ms, 1),
            (Robat, 1),
            (Ms, 5),
            (Coeng, 1),
            (Ms, 1),
            (Other, 9),
            (Ms, 1),
        ];
        let table: Vec<Category> = runs
            .iter()
            .flat_map(|&(c, n)| std::iter::repeat_n(c, n))
            .collect();
        assert_eq!(table.len(), 0x17DE - 0x1780);
        for (i, &want) in table.iter().enumerate() {
            let c = char::from_u32(0x1780 + i as u32).unwrap();
            assert_eq!(category(c), want, "U+{:04X}", c as u32);
        }
    }
}
