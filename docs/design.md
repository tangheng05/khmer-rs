# khmer-rs design

Status: draft for review, 10 December 2026.

## Why

Khmer text is hard for software in ways that Latin text is not:

- **The same word can be stored in different orders.** Khmer Unicode lets a typist enter subscripts, vowels and signs in more than one order that all look the same on screen. Unicode's own normalization (NFC) does not fix this, so search, matching, deduplication and spell checking miss text that looks identical.
- **Old documents use legacy fonts.** Many government, school and office files are still typed in Limon or ABC fonts, which put Latin letters under Khmer-looking glyphs. Copy the text out, search it, or open it without the font, and it is gibberish.
- **Speech systems need numbers spelled out, and back.** "15,000៛" must become words before a TTS voice can read it, and a speech-to-text transcript must turn words back into "15,000៛".
- **There are no spaces between words.** Line breaking, search, word counts and spell checking all need a word splitter first.

Good open tools exist for most of these, but each in a different language (Python, JavaScript, C), with different licenses, and none of them runs everywhere. There is also no open tool that converts a legacy-font **.docx** into Unicode while keeping its formatting.

khmer-rs puts these pieces in **one small, fast Rust library with no network access** that runs in a browser, in Python, on a server, in a CLI and in a Telegram bot, the same way [khqr-rs](https://github.com/tangheng05/khqr-rs) does for KHQR. Ordinary users get a website and a bot.

It is also the shared text layer for the author's other projects: samleng-tts (text → speech front end), the planned Khmer speech-to-text project (speech → text, numbers back to digits), and checksen (normalizing text before scam rules match it).

## Goals

1. **Normalize** Khmer text to one standard order, following Unicode Technical Note #61 (Khmer Encoding Structure).
2. **Convert legacy fonts** (Limon, then ABC) to Unicode: plain text first, then **.docx with formatting kept**.
3. **Verbalize and de-verbalize** numbers, money, dates, times, percentages and phone numbers, in both directions.
4. **Split** text into syllable clusters and words.
5. Run **everywhere** from one core: Rust crate, CLI, WASM (browser and Node), Python wheels.
6. A **website** where anyone can fix text or convert a file, entirely in their browser, offline after the first visit.
7. A **Telegram bot** that does the same for people who live in Telegram.

## Non-goals

- Spell checking and grammar (maybe later, once normalization and splitting are solid).
- OCR, speech, translation, transliteration to Latin script.
- Old binary `.doc`, PDF, `.xlsx` and `.pptx` (`.xlsx`/`.pptx` may come after `.docx`).
- Fonts and rendering (shaping is the OS's and HarfBuzz's job).
- A model of any kind. Everything here is rules and tables, deterministic and explainable.

## Anti-goals (would make it a failure even if it works)

- **Changing meaning silently.** A normalizer that "fixes" a valid word into a different word, or a converter that loses text, is worse than nothing. Every change must be testable and, in the UI, visible.
- **Uploading people's files.** The website converts files in the browser; nothing is sent anywhere. The bot holds files in memory only and never stores or logs them.
- **Copying code or data without respecting its license.** See [prior-art.md](prior-art.md).
- **Claiming to be better than existing tools without numbers.** Every comparison is backed by a published test set.

## Constraints

- Free to run: static website, a small VPS for the bot, no paid APIs.
- Core crate: no network, no async, no system dependencies; compiles to `wasm32-unknown-unknown`.
- Author works in Rust (khqr-rs, checksen, dual-rail) and TypeScript.

## Approaches considered

| | Approach | Trade-off |
|---|---|---|
| A | **Wrap existing tools** (call Tha, SIL's normalizer and the JS converter from one front end) | Fastest start, but three languages and runtimes, nothing runs offline in a browser and Python together, and licenses are mixed. |
| B | **One Rust core, ported from specs and checked against existing tools** (chosen) | More work up front, but one implementation everywhere, small WASM, and existing tools become the test oracle instead of a dependency. |
| C | **A web app only** (TypeScript, reuse the npm packages) | Quickest visible result, but no Python or Rust users, so it does not help samleng-tts, speech-to-text or checksen. |

B was chosen because the library is meant to be the shared layer for the other projects, which run in Python (samleng-tts) and Rust (checksen).

## Architecture

```
khmer-rs/
├── crates/
│   ├── khmer/          core: normalize, legacy, numbers, split (no deps beyond tables)
│   ├── khmer-docx/     .docx in, .docx out (zip + XML), uses khmer
│   ├── khmer-cli/      `khmer normalize | convert | say | read | split`
│   ├── khmer-wasm/     wasm-bindgen bindings for the website and npm
│   └── khmer-py/       PyO3 bindings, built with maturin
├── bot/                Telegram bot (teloxide)
├── web/                website (SvelteKit, static)
├── data/               tables (legacy font maps, number words, dictionary) with sources
├── tests/golden/       shared test cases, compared against other tools
└── docs/
```

Every layer above `khmer` is thin. Behavior lives in the core so the website, bot and Python give the same answer for the same input.

### Core modules

**`normalize`**: reorder each syllable cluster into the order UTN #61 defines; fix common typing mistakes that have one unambiguous intended form (for example a doubled vowel sign, or a deprecated character with a standard replacement); report each change with its position so the UI can show it. Two levels: `safe` (only reordering that cannot change meaning) and `fix` (also replacing known mistakes). Never touches non-Khmer text.

**`legacy`**: map tables per font family (Limon first: it is the most common; ABC next), plus the reordering legacy fonts need (in Limon, some vowels are typed before the consonant they follow in Unicode). Output always goes through `normalize`. Also a detector that guesses whether pasted Latin-looking text is legacy-encoded Khmer, with a confidence score, so the website can offer conversion.

**`numbers`**: `say` turns digits into Khmer words (cardinals, decimals, money in riel and dollars, dates, times, percentages, phone numbers read digit by digit). `read` does the reverse for speech-to-text transcripts. Both Khmer digits (០–៩) and ASCII digits are accepted.

**`split`**: syllable clusters (needed for cursor movement, line breaking and the other modules), then words using a dictionary with maximal matching, building on or learning from [chamkho](https://crates.io/crates/chamkho) (Apache-2.0).

### khmer-docx

A `.docx` is a zip of XML parts. For `word/document.xml`, headers, footers, footnotes and endnotes: find text runs whose font (directly or through `styles.xml`) is a known legacy font, merge adjacent runs in the same font and formatting (a word can be split across runs), convert, and replace the font with a Unicode Khmer font chosen by the user (default: Khmer OS Siemreap, falling back to Noto Sans Khmer). Everything else in the zip is copied byte for byte. A report lists what changed and anything skipped.

### Website (`web/`)

Pages, each one tool, Khmer by default with English:

1. **Fix text**: paste text, see it normalized with changes highlighted, copy the result.
2. **Convert legacy text**: paste Limon/ABC text, get Unicode.
3. **Convert a .docx**: drop a file, download the converted file and see the report. Runs in a Web Worker.
4. **Numbers**: type digits and see the words, or the reverse.
5. **Split**: see where the words are.

Promise on every page: "Your text and files never leave your device."

### Bot (`bot/`)

Send a `.docx` and get it back converted with a short report; send text to get it normalized (or converted, if it looks like legacy text); `/say 15000៛` and `/read …` for numbers. Khmer and English replies. Files are kept in memory only, never stored or logged; size cap 20 MB; per-user rate limit in memory (moka), like checksen.

## Tech stack

| Part | Choice | Why |
|---|---|---|
| Core | Rust stable, MSRV pinned, `#![forbid(unsafe_code)]` | Same as khqr-rs. |
| Tables | Plain data files in `data/`, compiled in with `include_str!` or a build script | Easy to review, cite and correct by pull request. |
| `.docx` | `zip` + `quick-xml` | Both are pure Rust and compile to WASM. |
| WASM | `wasm-bindgen` + `wasm-pack`, published to npm as `khmer-rs` | Same as khqr-wasm. |
| Python | PyO3 + maturin, abi3 wheels, published to PyPI as `khmer-rs` | `khmer` on PyPI is taken by an unrelated bioinformatics package. |
| CLI | `clap` | |
| Bot | `teloxide`, `tokio`, `moka` | Same as checksen, so the patterns carry over. |
| Website | **SvelteKit 2 + Svelte 5 + TypeScript**, `adapter-static`, Vite, Tailwind CSS 4 | Fully static (no server to run or pay for), small bundles, file-based routes for `/km` and `/en`. Next.js would need a server for nothing; plain HTML (as in the feedback repo) gets messy with five tools, two languages and a worker. |
| Website, offline | Service worker caching the app and the `.wasm` | Works with no connection after the first visit. |
| Website, fonts | Self-hosted Noto Sans Khmer and Kantumruy Pro (both OFL) | No requests to Google Fonts, keeping the "nothing leaves your device" promise. |
| Website, tests | Vitest for logic, Playwright for the pages | |
| Hosting | Cloudflare Pages (website), the existing VPS (bot) | Free; static. |
| CI | GitHub Actions: `fmt`, `clippy -D warnings`, tests, WASM build, Python wheel build, golden tests, web build and tests | Same gate style as khqr-rs and checksen. |

Package names checked on 10 December 2026: crate `khmer` is free on crates.io; `khmer-rs` is free on npm and PyPI.

## How results stay trustworthy

- **Golden tests** in `tests/golden/` (JSON Lines: input, expected output, source of the case). Every binding runs the same file.
- **Cross-checks** against existing tools, run by a script outside CI that writes a disagreement report: Tha for numbers, SIL's khmer-normalizer for normalization, the JS legacy converter for Limon. Each disagreement is reviewed by a native speaker and becomes a golden case either way.
- **Round-trip properties** (`proptest`): normalizing twice equals normalizing once; normalized text renders the same as the input; `read(say(n)) == n`.
- **Fuzzing** (`cargo-fuzz`) of `normalize`, `legacy` and `khmer-docx` for panics, like khqr-rs.
- **Real documents**: a small set of legacy `.docx` files with permission to publish, converted and checked by hand.

## Decided in conversation

- Build a Khmer text toolkit in Rust (chosen 10 December 2026 over a Telegram shop and other ideas).
- It needs a good website, and a bot.
- New public repo on the author's GitHub; plans live here.
- `CLAUDE.md` stays local: not pushed and not listed in `.gitignore` (it is in `.git/info/exclude`).

## Left to the builder (my calls, open to change)

- Repo name `khmer-rs`, crate `khmer`, npm and PyPI name `khmer-rs`.
- The website stack above, and Cloudflare Pages.
- Limon before ABC; `.docx` before other formats.
- MIT license, matching khqr-rs.
- Names for the website and bot (not decided).
