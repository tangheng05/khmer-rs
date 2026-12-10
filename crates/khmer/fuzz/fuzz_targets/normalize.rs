#![no_main]

use khmer::{normalize_with, Lang};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else { return };
    for lang in [Lang::Km, Lang::Xhm] {
        let n = normalize_with(text, lang);
        if lang == Lang::Km {
            assert!(n.text.chars().count() <= text.chars().count());
        }
        for c in &n.changes {
            assert!(text.is_char_boundary(c.range.start) && text.is_char_boundary(c.range.end));
            assert_eq!(&text[c.range.clone()], c.before);
        }
    }
});
