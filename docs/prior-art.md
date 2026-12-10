# Prior art and licenses

Checked 10 December 2026 (licenses from each repository's LICENSE file where available). Re-check before porting anything. Details are in [research.md](research.md).

| Area | Tool | Language | License | How khmer-rs uses it |
|---|---|---|---|---|
| Encoding structure | [UTN #61](https://unicode.org/notes/tn61/utn61-Khmer_Encoding_Structure_V2.pdf) reference implementation (`khnormal`, `khtest`) | Python | MIT (SIL Global) | **Ported** to Rust for `normalize` and `check`, with credit; also a differential oracle. |
| Normalization | [sillsdev/khmer-normalizer](https://github.com/sillsdev/khmer-normalizer) | TypeScript | MIT (SIL International) | Differential oracle. |
| Search folding | [KhmerSyllableReordering](https://github.com/Trey314159/KhmerSyllableReordering) | Java / Perl / Python | check | Ideas and test cases for `fold`. |
| Numbers (both ways) | [Tha](https://pypi.org/project/tha/) | Python, finite-state | Apache-2.0 | Oracle; its grammars may run in Rust through `rustfst` (then add an Apache NOTICE). Credited in the README. |
| Numbers | CLDR Khmer spell-out rules | data | Unicode License | Reference and test cases. |
| Legacy fonts | [KhmerConverter](https://github.com/olivierberten/KhmerConverter) `fontdata.xml`, [seanghay's TypeScript port](https://github.com/seanghay/khmer-unicode-converter) | Python / TypeScript | **LGPL-2.1** | Decision pending: port into an LGPL `khmer-legacy` crate, or build new tables and use these only as an oracle (design §11). |
| Legacy fonts | [buganini/khmerconv](https://github.com/buganini/khmerconv) | C | LGPL parts | Reference only. |
| Word splitting | [chamkho](https://crates.io/crates/chamkho) | Rust | Apache-2.0 | Dictionary splitter candidate. |
| Word splitting | [ICU4X icu_segmenter](https://icu4x.unicode.org/2_1/tsdoc/classes/WordSegmenter.html) | Rust | Unicode License | LSTM splitter candidate (feature-gated). |
| Word splitting | [wordcut-engine](https://codeberg.org/mekong-lang/wordcut-engine) | Rust | LGPL-2.1 | Not used. |
| Word splitting | [khmercut](https://lib.rs/crates/khmercut), charabia | Rust | check | Comparison. |
| Spelling | SBBIC hunspell-km | dictionary | GPL-3.0 | Not used (out of scope, license). |

## Where khmer-rs differs

1. One Rust implementation that runs in the browser, Python, servers and the CLI, with the same answers everywhere.
2. Validation (`check`), a search key (`fold`) and confusable skeletons, not only normalization.
3. Legacy `.docx` and `.odt` conversion that keeps formatting, both directions for plain text.
4. A website that works offline and never uploads anything, a bot, and developer tools (lint, GitHub Action, search tokenizers).
5. A public golden test set, checked against every tool above.
