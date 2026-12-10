use khmer::{fold, normalize, skeleton, FoldOptions};
use proptest::prelude::*;

fn text() -> impl Strategy<Value = String> {
    let ch = prop_oneof![
        8 => (0x1780u32..=0x17FF).prop_map(|c| char::from_u32(c).unwrap()),
        2 => (0x200Bu32..=0x200D).prop_map(|c| char::from_u32(c).unwrap()),
        2 => proptest::char::range(' ', '~'),
        1 => prop_oneof![Just('😀'), Just('👋'), Just('\u{25CC}')],
    ];
    proptest::collection::vec(ch, 0..24).prop_map(|v| v.into_iter().collect())
}

// Leaves out the inputs where the reference itself is not idempotent (docs/research.md,
// "Upstream questions" 2-5): U+200D; a pre-base vowel with -u; 17C1 or 17BE with 17B6;
// U+200C after a coeng.
fn text_without_known_quirks() -> impl Strategy<Value = String> {
    text().prop_map(|s| {
        let mut s = s
            .replace('\u{200D}', "")
            .replace("\u{17D2}\u{200C}", "\u{17D2}");
        if s.contains('\u{17BB}') {
            s.retain(|c| !('\u{17BE}'..='\u{17C5}').contains(&c));
        }
        if s.contains('\u{17B6}') {
            s.retain(|c| c != '\u{17C1}' && c != '\u{17BE}');
        }
        s
    })
}

fn is_khmer(c: char) -> bool {
    ('\u{1780}'..='\u{17DD}').contains(&c) || c == '\u{200C}' || c == '\u{200D}'
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    #[test]
    fn normalize_is_idempotent(x in text_without_known_quirks()) {
        let n = normalize(&x);
        prop_assert_eq!(normalize(&n), n);
    }

    #[test]
    fn normalize_never_lengthens(x in text()) {
        prop_assert!(normalize(&x).chars().count() <= x.chars().count());
    }

    #[test]
    fn fold_ignores_normalization(x in text()) {
        prop_assert_eq!(fold(&normalize(&x), FoldOptions::default()), fold(&x, FoldOptions::default()));
    }

    #[test]
    fn skeleton_is_idempotent(x in text()) {
        let s = skeleton(&x);
        prop_assert_eq!(skeleton(&s), s);
    }

    #[test]
    fn non_khmer_kept_in_order(x in text()) {
        let keep = |s: &str| s.chars().filter(|&c| !is_khmer(c)).collect::<String>();
        prop_assert_eq!(keep(&normalize(&x)), keep(&x));
    }
}
