#![no_main]

use khmer::{check, Lang};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else { return };
    for lang in [Lang::Km, Lang::Xhm] {
        let mut end = 0;
        for p in check(text, lang) {
            assert!(text.is_char_boundary(p.range.start) && text.is_char_boundary(p.range.end));
            assert!(p.range.start >= end && p.range.start < p.range.end);
            end = p.range.end;
        }
    }
});
