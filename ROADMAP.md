# Roadmap

Each milestone ends with something people can use. The design is in [docs/design.md](docs/design.md).

## M0: Foundations

- [ ] Cargo workspace (`crates/khmer`, `crates/khmer-cli`), MIT license, toolchain and rustfmt as in khqr-rs
- [ ] CI: `cargo fmt --check`, `clippy -D warnings`, `cargo test`, WASM build check
- [ ] Golden test format (`tests/golden/*.jsonl`: `input`, `expected`, `source`) and a runner
- [ ] Syllable cluster splitting (every other module needs it)
- [ ] Licenses of the tools in [docs/prior-art.md](docs/prior-art.md) re-checked and noted

## M1: Normalize

- [ ] `normalize::safe`: reorder clusters per UTN #61
- [ ] `normalize::fix`: known typing mistakes with one intended form
- [ ] Change report with byte and character positions
- [ ] Properties: idempotent; leaves non-Khmer text alone
- [ ] Cross-check script against SIL khmer-normalizer; disagreements reviewed
- [ ] `khmer normalize` in the CLI
- [ ] Fuzz target
- [ ] Publish `khmer` 0.1 to crates.io

## M2: Website, first version

- [ ] `crates/khmer-wasm` with wasm-bindgen
- [ ] `web/`: SvelteKit + Svelte 5 + TypeScript, static, Khmer and English
- [ ] Fix text page with highlighted changes
- [ ] Self-hosted Khmer fonts; no third-party requests
- [ ] Offline after first visit (service worker)
- [ ] Playwright tests; deploy to Cloudflare Pages
- [ ] Publish `khmer-rs` to npm

## M3: Legacy fonts

- [ ] Limon map tables in `data/`, with source and license
- [ ] `legacy::to_unicode` for plain text, then `normalize`
- [ ] Legacy text detector with a confidence score
- [ ] ABC tables
- [ ] Cross-check against the JS converter
- [ ] Website: convert legacy text page; fix text page offers conversion when it detects legacy text

## M4: .docx

- [ ] `crates/khmer-docx`: runs, styles, headers, footers, footnotes
- [ ] Merge split runs; replace the font; copy every other part unchanged
- [ ] Conversion report
- [ ] Hand-checked set of real legacy documents (with permission)
- [ ] Fuzz target
- [ ] Website: drop a file, convert in a Web Worker, download

## M5: Bot

- [ ] `bot/` with teloxide: `.docx` in, `.docx` out; text normalize or convert; Khmer and English
- [ ] Memory only, 20 MB cap, rate limit; nothing stored or logged
- [ ] Deploy to the VPS

## M6: Numbers

- [ ] `numbers::say`: cardinals, decimals, riel and dollars, dates, times, percentages, phone numbers
- [ ] `numbers::read`: the reverse, for speech-to-text transcripts
- [ ] `read(say(n)) == n` property
- [ ] Cross-check against Tha
- [ ] Website numbers page; `/say` and `/read` in the bot

## M7: Python and word splitting

- [ ] `crates/khmer-py` with PyO3 and maturin; publish `khmer-rs` to PyPI
- [ ] Try it as samleng-tts's text front end
- [ ] `split::words` (building on chamkho); website split page

## Later

- `.xlsx` and `.pptx`
- More legacy font families
- Spell checking
- A checksen feature that normalizes text before its rules run
