# Roadmap

Each milestone ends with something people can use. Design: [docs/design.md](docs/design.md). Research: [docs/research.md](docs/research.md). Plan for M0–M1: [docs/plans/2026-12-10-m0-m1-normalize.md](docs/plans/2026-12-10-m0-m1-normalize.md).

## M0: Foundations

- [ ] Cargo workspace (`crates/khmer`, `crates/khmer-cli`), MIT, toolchain and rustfmt as in khqr-rs
- [ ] CI on Linux, macOS, Windows: fmt, clippy `-D warnings`, tests, WASM build
- [ ] Golden test format (`tests/golden/*.jsonl`) and runner
- [ ] Character categories (UTN #61) and `cluster` iterator
- [ ] `tools/oracle/`: run the reference khnormal/khtest (Python) on any input
- [ ] Test corpus script (Khmer Wikipedia, FineWeb-2 Khmer sample), kept out of git

## M1: Normalize, check, fold

- [ ] `normalize` ported from khnormal: category sort, invisible-character cleanup, "do not use" replacements, shifter rules, robat and coeng ro order
- [ ] Change list with spans and reason codes
- [ ] `check` (khtest counterpart) with reasons
- [ ] `fold`: coeng da → ta, deprecated characters, confusables, invisible characters, digit option
- [ ] `confusable` skeletons from UTN #61's tables
- [ ] `RULES_VERSION`
- [ ] Differential test against the reference on the corpus: zero unexplained disagreements
- [ ] Properties (idempotent, never longer, fold ∘ normalize = fold); fuzz targets; criterion benchmarks
- [ ] CLI: `khmer normalize | check | fold`
- [ ] Publish `khmer` 0.1 to crates.io

## M2: Website v1, Text doctor

- [ ] `crates/khmer-wasm`; publish `khmer-rs` to npm
- [ ] `web/`: SvelteKit 3, Svelte 5, TypeScript, Tailwind 4, Paraglide; Khmer and English
- [ ] Text doctor home: findings, highlighted changes, one-click fixes, copy
- [ ] Web Worker, offline service worker, installable PWA
- [ ] Self-hosted fonts, no third-party requests, WCAG 2.2 AA
- [ ] Vitest, Playwright (desktop and mobile), Lighthouse budgets in CI
- [ ] Deploy to Cloudflare Pages

## M3: Legacy text

- [ ] Licensing decision (design §11), then `crates/khmer-legacy`
- [ ] Limon and ABC tables; visual → logical reordering; then `normalize`
- [ ] Byte, cp1252-string and Private Use Area inputs
- [ ] Unicode → legacy
- [ ] `legacy::detect` with confidence; font-name → encoding table
- [ ] Other encodings (ABC-ZWSP, ABC2, ABC3, Baidok, FK, Kaoh Kong, Khek, Rasmei, Truth)
- [ ] Differential test against KhmerConverter
- [ ] Website: the doctor detects legacy text and offers conversion

## M4: Office documents

- [ ] `crates/khmer-office`: streaming rewrite of `.docx` parts, every other entry copied byte for byte
- [ ] Effective-font resolution through styles; run merging; `w:sym`
- [ ] Complex-script properties (`w:cs` font, `szCs`, `bCs`, `iCs`, language)
- [ ] Font choice; conversion report
- [ ] `.odt`
- [ ] Zip-bomb and size caps; fuzzing
- [ ] Real-document test set (with permission), checked by hand and in Word, LibreOffice and Google Docs
- [ ] Website: Convert a document page; Android share target

## M5: Bot

- [ ] `bot/` (teloxide): documents in and out, text doctor, `/say`, `/read`, `/split`, inline mode
- [ ] Mini App button opening the website for on-device conversion
- [ ] Memory only, 20 MB cap, rate limits; nothing stored or logged
- [ ] Deploy to the VPS

## M6: Numbers

- [ ] Compare hand-written rules with Tha's grammars running under `rustfst`; pick by accuracy, size and speed
- [ ] `say`: cardinals, decimals, ordinals, riel and dollars, dates, times, percentages, phone numbers, ranges
- [ ] `read` for speech-to-text transcripts
- [ ] `read(say(n)) == n`; differential test against Tha and CLDR
- [ ] Website Numbers page; bot commands

## M7: Words and Python

- [ ] `split`: dictionary splitter (building on chamkho) and ICU4X LSTM behind a feature; measure both; `insert_zwsp`
- [ ] `crates/khmer-py`; publish `khmer-rs` wheels to PyPI
- [ ] Use it as samleng-tts's text front end; use `read` in the speech-to-text project
- [ ] Website Words page

## M8: Integrations

- [ ] `khmer lint` for translation files and a GitHub Action
- [ ] tantivy tokenizer
- [ ] Offer normalization and folding upstream to charabia (Meilisearch)
- [ ] checksen: normalize and fold before rules; Khmer confusable names

## Later

- Postgres extension (pgrx) for Khmer full-text search
- `.xlsx` and `.pptx`
- HarfBuzz-based "renders the same" checker as a published tool
- Spell checking
