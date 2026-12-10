#![no_main]

use khmer::{fold, skeleton, FoldOptions};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let f = fold(text, FoldOptions::default());
    assert_eq!(fold(&f, FoldOptions::default()), f);
    let _ = fold(text, FoldOptions { ascii_digits: true });
    let _ = skeleton(text);
});
