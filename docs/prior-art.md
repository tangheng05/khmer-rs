# Prior art

Existing open tools, what khmer-rs takes from each, and the license to respect. Checked 10 December 2026; re-check a license before porting any code or data.

| Area | Tool | Language | License | How khmer-rs uses it |
|---|---|---|---|---|
| Encoding structure | [Unicode Technical Note #61](https://unicode.org/notes/tn61/utn61-Khmer_Encoding_Structure_V2.pdf), [L2/22-290](https://www.unicode.org/L2/L2022/22290-khmer-encoding.pdf) | spec | | The definition `normalize` implements. |
| Normalization | [SIL khmer-normalizer](https://github.com/sillsdev/khmer-normalizer) | JS / Python | listed as "other": check | Test oracle only, until the license is clear. |
| Normalization | [seanghay/betterkhmer](https://github.com/seanghay/betterkhmer), [khmernormalizer](https://pypi.org/project/khmernormalizer) | Python | check | Test oracle. |
| Numbers (both ways) | [Tha](https://pypi.org/project/tha/) ([paper](https://arxiv.org/pdf/2609.30984)) | Python, finite-state | Apache-2.0 | Test oracle; it already does text normalization and inverse normalization well. khmer-rs's reason to exist here is running everywhere, not replacing it. Credit it in the README. |
| Numbers | [Google's TTS normalization grammars](https://research.google/pubs/text-normalization-for-bangla-khmer-nepali-javanese-sinhala-and-sundanese-tts-systems) | grammar | check | Reference and test cases. |
| Legacy fonts | [seanghay/khmer-unicode-converter](https://github.com/seanghay/khmer-unicode-converter) | JS | Apache-2.0 | Test oracle; possible source of Limon tables with attribution. |
| Legacy fonts | [KhmerConverter](https://dyn.manpages.debian.org/unstable/khmerconverter/khmerconverter.1) (Khmer OS), [buganini/khmerconv](https://github.com/buganini/khmerconv) | Python / C | LGPL parts: check | Reference only. Handles text, HTML and ODT, not .docx. |
| Word splitting | [chamkho](https://crates.io/crates/chamkho) | Rust | Apache-2.0 | Candidate dependency or source for `split`. |
| Word splitting | [khmercut](https://lib.rs/crates/khmercut), charabia's Khmer segmenter | Rust | check | Comparison. |
| Word splitting | [wordcut-engine](https://codeberg.org/mekong-lang/wordcut-engine) | Rust | LGPL-2.1 | Not used (license). |
| Search | [Khmer Word Search paper](https://arxiv.org/pdf/2112.08918), [KhmerSyllableReordering](https://github.com/Trey314159/KhmerSyllableReordering) | | | Background on why normalization matters for search. |

## Where khmer-rs differs

1. One implementation in Rust that runs in the browser, Python, servers and the CLI.
2. Legacy `.docx` conversion that keeps formatting.
3. A website that works offline and never uploads anything, and a bot.
4. A public, shared golden test set across all of the above.
