# khmer-rs design

Status: draft v2 for review, 10 December 2026. Sources for every claim are in [research.md](research.md); licenses are in [prior-art.md](prior-art.md).

## 1. Why

Software handles Khmer text badly in four ways:

1. **One word, many encodings.** Khmer Unicode lets the parts of a syllable be typed in different orders that look the same on screen. Unicode's own normalization (NFC) does not help: only two Khmer characters have a combining class, so NFC reorders nothing. Search, deduplication, spell checking and scam rules miss text that looks identical. Coeng ta (្ត) and coeng da (្ដ) look the same in modern fonts, and Unicode Technical Note #61 found that people mistype them constantly.
2. **Legacy fonts.** Many office, school and government files are still typed in Limon, ABC and other pre-Unicode fonts, which draw Khmer shapes over Latin bytes. Copy, search or open them without the font and you get gibberish. Older software (AutoCAD, some print shops) still needs the reverse direction.
3. **Numbers in speech.** Text-to-speech needs "15,000៛" as words; speech-to-text needs the words back as "15,000៛".
4. **No spaces between words.** Line breaking, search, word counts and spell checking all need a word splitter.

Open tools exist for parts of this, but in Python, JavaScript and C, under mixed licenses, and none runs in a browser, in Python and in Rust from one implementation. **No open tool converts a legacy `.docx` while keeping its formatting**, and none checks Khmer text for invalid or confusable sequences from a browser.

khmer-rs is **one small Rust core, with no network access, exposed everywhere** (crate, CLI, WASM, Python, a website, a Telegram bot), in the same way [khqr-rs](https://github.com/tangheng05/khqr-rs) is for KHQR.

## 2. Who it is for

| Who | What they do with it |
|---|---|
| Office and school workers with old documents | Drop a Limon `.docx` on the website or send it to the bot; get a Unicode file back with the same layout. |
| Anyone pasting Khmer text | The website checks it: legacy text, invalid sequences, coeng da/ta, mixed digits. Fix in one click. |
| Developers | The crate, npm and PyPI packages; a CLI and GitHub Action that lint Khmer strings in translation files; search tokenizers. |
| Search and NLP | Normalization and a search key (`fold`) for indexes, plus word splitting. |
| The author's projects | samleng-tts (text front end), Khmer speech-to-text (numbers back to digits), checksen (normalize and fold before rules; Khmer lookalike names). |

## 3. Goals, non-goals, anti-goals

**Goals**

1. `normalize`: one standard order for Khmer text, per UTN #61, without changing how it looks.
2. `check`: report sequences that are invalid under UTN #61 (the ones that render with dotted circles), with positions and reasons.
3. `fold`: an aggressive search key (normalized, invisible characters removed, deprecated characters replaced; lookalike sequences are merged separately by `skeleton`). Never used for display.
4. `legacy`: legacy fonts ↔ Unicode for the encodings people actually have (Limon and ABC first), in plain text and in `.docx` and `.odt` with formatting kept.
5. `numbers`: numbers, money, dates, times, percentages and phone numbers to Khmer words, and back.
6. `split`: syllable clusters and words, optionally inserting zero-width spaces.
7. Same answer on every surface, fast enough for a whole book in a browser.
8. A website that works offline and never uploads anything, and a bot for people who live in Telegram.

**Non-goals (for now):** spell checking, OCR, speech, translation, romanization, the lunar calendar (good libraries already exist: momentkh, Chhankitek), binary `.doc`, PDF, keyboards, fonts and shaping.

**Anti-goals: these would make it a failure even if it works**

- **Changing meaning silently.** `normalize` must render the same as its input. Anything that can change meaning (`fold`, fixing mistakes) is a separate, named operation, and the website shows every change.
- **Uploading people's text or files.** The website processes everything on the device. The bot keeps files in memory only and never stores or logs them.
- **Ignoring licenses.** Every ported table and algorithm names its source and license, and crates carry the license their contents require.
- **Unbacked claims.** Every comparison with another tool is backed by published test data.

## 4. Approaches considered

| | Approach | Trade-off |
|---|---|---|
| A | Wrap the existing tools behind one front end | Fast start, but three runtimes, nothing works offline in the browser together with Python, and licenses are mixed. |
| **B** | **One Rust core: ported from the specs and reference implementations, checked against existing tools by differential testing** | More work up front, but one implementation everywhere, a small WASM file, and existing tools become test oracles instead of dependencies. |
| C | A web app only, using the npm packages | Quickest visible result, but helps no Rust or Python users, so not samleng-tts, speech-to-text or checksen. |

**B is chosen** because the library is meant to be the shared layer for projects in Rust and Python.

## 5. Architecture

```
khmer-rs/
├── crates/
│   ├── khmer/            core (MIT): cluster, normalize, check, fold, confusable, numbers, split
│   ├── khmer-legacy/     legacy font tables and conversion (license: see §11)
│   ├── khmer-office/     .docx and .odt in → out, lossless except converted runs
│   ├── khmer-cli/        `khmer normalize|check|fold|convert|say|read|split|lint`
│   ├── khmer-wasm/       wasm-bindgen; npm package `khmer-rs`
│   └── khmer-py/         PyO3 + maturin; PyPI package `khmer-rs`
├── integrations/         tantivy tokenizer, GitHub Action (later: Postgres via pgrx)
├── bot/                  Telegram bot
├── web/                  website (SvelteKit 3, static, PWA, Telegram Mini App mode)
├── data/                 tables with source + license headers
├── tests/golden/         shared cases, run by every binding
└── tools/oracle/         scripts that run other tools for differential tests (not shipped)
```

All behavior lives in the crates; bindings, the bot and the website are thin. Every public function returns its result **and a change list** (span, before, after, reason code), so any surface can explain what it did.

### 5.1 `cluster`

Splits text into orthographic syllables (base + robat? + coengs + shifter? + vowels + modifiers + final?) using the character categories of UTN #61. Everything else builds on it. Zero-allocation iterator over `&str`.

### 5.2 `normalize` (render-preserving)

A port of **khnormal**, the MIT reference implementation in UTN #61 by SIL Global:

1. Categorize each character (Base, Robat, Coeng, Shift, ZWNJ, VPre, VB, VA, VPost, MS, MF, final-coeng ZWJ).
2. Inside each syllable, stable-sort components by category.
3. Collapse repeated invisible characters after a coeng.
4. Replace "do not use" sequences with their equivalents (for example `17C1 17B8` → `17BE`, `17C1 17B6` → `17C4`, `17BE 17B6` → `17C4 17B8`).
5. Apply the consonant-shifter rules (series 1/2 context, `17BB` + above vowel → shifter, ZWNJ only where it changes rendering).
6. Robat directly after the base; coeng ro after other coengs.

Output is never longer than input and renders the same. Modern Khmer (`km`) by default; Middle Khmer (`xhm`) as an option, as in the reference.

**Implementation:** a faithful port. The reference's replacement rules use look-ahead, which Rust's `regex` crate does not support, so they run on `fancy-regex` (backtracking, like Python's `re`), one short syllable at a time. `check`'s variable-length look-behind is evaluated by hand. If `fancy-regex` breaks the WASM size budget in M2, the rules are rewritten by hand with the differential test as the safety net. The reference's coeng da → ta step is part of `normalize` (the two render identically); its lunar-date rules can never fire inside a syllable and are not ported. The Python reference runs as the **differential oracle** over large corpora (SIL's TypeScript `khmer-normalizer` fixtures are golden cases): any disagreement fails the build until it is explained.

### 5.3 `check`

The `khtest` counterpart: is this text valid under UTN #61? It returns each invalid span with a reason (for example "vowel before coeng", "two vowels", "deprecated character ឣ"). Used by the website's checker, `khmer lint`, and anything that wants to accept only clean text (forms, datasets).

### 5.4 `fold` (search key, not for display)

For indexes and matching only:

- normalize first (which already stores coeng da as coeng ta, UTN #61's preferred form), then
- deprecated characters → replacements (ឣ → អ, ឤ → អា, ៘ → ។ល។),
- remove ZWSP, ZWNJ, ZWJ, soft hyphen,
- Khmer digits ↔ ASCII digits (option).

Similar in spirit to Trey Jones's Khmer syllable reordering, which Wikimedia's search plugin uses as an Elasticsearch filter.

### 5.5 `confusable`

A skeleton function in the style of Unicode UTS #39, built from UTN #61's confusables tables (for example ទ្ប vs ឡ, ឪ vs ឱ). Two strings that could fool a reader produce the same skeleton. checksen can use it to catch Khmer bank names spelled with lookalike sequences.

### 5.6 `legacy`

- **Encodings:** the ones in KhmerConverter's data: Limon, ABC, ABC-ZWSP, ABC2, ABC3, Baidok, FK, Kaoh Kong, Khek, Rasmei, Truth. Limon and ABC are tested and documented first.
- **Both directions.** Legacy → Unicode always ends with `normalize`. Unicode → legacy serves software that cannot shape Unicode Khmer (AutoCAD, some printers).
- **Bytes, not strings.** Legacy text is byte-based (cp1252 on Windows). Inputs can be bytes, cp1252-decoded strings, or characters in the Private Use Area `U+F020–U+F0FF`, which Word can use for symbol-charset fonts (mapped back by subtracting `0xF000`; to be confirmed on real Limon documents). Every path that real files show is tested.
- **Reordering:** legacy fonts store visual order (pre-base vowels and coeng ro before the consonant); conversion moves them to logical order before normalizing.
- **Detection:** `legacy::detect(text) -> Option<(Encoding, confidence)>` scores pasted Latin-looking text against each table plus a small Khmer syllable model, so the website can say "this looks like Limon text, convert it?"
- **Font names → encoding:** a table of real font names (Limon S1–S7, R1–R5, F1–F7, LmnTT…, ABC-TEXT-…) so documents are detected by font, not by guessing.

### 5.7 `numbers`

- `say`: cardinals (up to at least 10¹⁵, with ពាន់, ម៉ឺន, សែន, លាន…), decimals, negatives, ordinals, riel (៛, រៀល) and dollars ($, ដុល្លារ, with cents), dates in common Cambodian formats, times, percentages, phone numbers digit by digit, ranges. Khmer and ASCII digits both accepted. Policy options where usage varies (for example reading 10,000 as ម៉ឺន or ដប់ពាន់).
- `read`: inverse, for speech-to-text transcripts: words → digits, money, dates.
- **Implementation choice, decided in M6 by measurement:** (a) hand-written rules checked against Tha; or (b) compile Tha's Apache-2.0 finite-state grammars to FST files and run them with `rustfst` in Rust (to verify that `rustfst` reads them and builds for WASM). That would match Tha's behavior exactly, at the cost of data size. Also checked against CLDR's Khmer number spell-out rules (Unicode license).

### 5.8 `split`

- Syllable clusters (from §5.1).
- Words, pluggable: `Dictionary` (maximal matching over a word list, building on chamkho, Apache-2.0) and `Icu` (ICU4X `icu_segmenter`, which uses an LSTM model for Khmer). Both are measured on the same test set and the better default wins; ICU is feature-gated because of its data size.
- `insert_zwsp`: add zero-width spaces between words, which helps line breaking in apps without Khmer dictionaries.

### 5.9 Rules version

Normalization rules may change as UTN #61 evolves. Every crate exports `RULES_VERSION`, and normalized output is stable within a version, so search indexes know when to re-index. A change in output is a minor-version bump with a changelog entry listing what changed.

## 6. Office documents (`khmer-office`)

**Approach:** stream-rewrite the XML parts with `quick-xml` and copy every other zip entry byte for byte. A library that parses into a model and writes it back (such as `docx-rs`) can drop features it doesn't model, which is unacceptable for people's documents.

**.docx details** (WordprocessingML):

- Parts: `document.xml`, headers, footers, footnotes, endnotes, comments, text boxes (`w:txbxContent`), and `styles.xml` for inherited fonts.
- A run is legacy text when its effective `w:rFonts` (`w:ascii`/`w:hAnsi`, or inherited from its style or the document defaults) names a known legacy font. `w:sym` elements with a legacy font are handled too.
- **Merging runs:** Word splits a word across runs (spell-check marks, revision ids). Adjacent runs with the same font and formatting are merged before converting, otherwise a split syllable converts wrongly.
- **Complex-script properties:** Word renders Khmer with the complex-script font and properties. So converted runs set `w:rFonts w:cs` (and the other slots) to the chosen Unicode font, and copy size and style into their complex-script versions: `w:sz` → `w:szCs`, `w:b` → `w:bCs`, `w:i` → `w:iCs`. Without this, bold and size are lost. The complex-script language is set to `km-KH` (exact attribute to be confirmed against what Word writes).
- **Fonts offered:** Khmer OS Siemreap and Khmer OS Battambang (widely installed in Cambodia; to confirm with users), Noto Sans/Serif Khmer, and Google-Fonts families (Battambang, Siemreap, Kantumruy Pro) for people who open files in Google Docs.
- Revisions (tracked changes), fields and hyperlinks are preserved; only text nodes inside legacy runs change.
- **Report:** runs converted per font, anything skipped and why (for example an unknown legacy font).

**.odt:** the same approach on `content.xml` and `styles.xml` (`style:font-name-complex`, `fo:font-size-complex`…).

**Safety:** caps on total uncompressed size, entry count and compression ratio (zip bombs); no DTD or entity expansion; macro-enabled `.docm` is refused by the bot and passed through unchanged by the library.

## 7. Website (`web/`)

**Home is the "Text doctor":** paste text and see, at once:

```
┌────────────────────────────────────────────────────────┐
│  បិទភ្ជាប់អត្ថបទ / Paste Khmer text                     │
│  ┌──────────────────────────────────────────────────┐  │
│  │ ...                                              │  │
│  └──────────────────────────────────────────────────┘  │
│  ⚠ Looks like Limon text (94%)       [Convert]         │
│  ● 3 syllables typed out of order    [Fix]  (shown)    │
│  ● 1 coeng da that should be ta      [Fix]             │
│  ● Mixed Khmer and ASCII digits      [Make all Khmer]  │
│  [Copy result]                                         │
└────────────────────────────────────────────────────────┘
```

Other pages: **Convert a document** (drop `.docx`/`.odt`, choose a font, download, read the report); **Numbers** (both directions); **Words** (split, insert ZWSP); **Developers** (API docs, playground, links to crates.io, npm and PyPI).

**Platform features:**
- **Offline** after first visit: a service worker caches the app and the `.wasm`.
- **Installable** (PWA). On Android, the **Web Share Target API** lets people share a `.docx` from their file manager or Telegram straight into the installed app.
- **Telegram Mini App mode:** the bot opens the same site inside Telegram, so conversion still happens on the phone.
- All work runs in a **Web Worker** so the page never freezes; big files show progress.
- **Khmer typography:** self-hosted Kantumruy Pro (UI) and Noto Sans Khmer (text), both OFL; taller line height for stacked coengs (W3C Khmer layout requirements); no third-party requests at all.
- Khmer first, English second; WCAG 2.2 AA; keyboard accessible.
- **Budgets:** first load under 300 KB gzipped excluding fonts; core `.wasm` under 250 KB gzipped (word-splitting data loads only on the Words page); a 100-page `.docx` converts in under 2 s on a mid-range Android phone.

## 8. Bot (`bot/`)

- Send `.docx`/`.odt` → converted file back, plus a short report.
- Send text → the doctor's findings and a fixed version.
- `/say 15000៛`, `/read …`, `/split …`, and inline mode (`@bot text`) for quick fixes in any chat.
- A button that opens the Mini App for on-device conversion.
- Khmer and English; files in memory only, never stored or logged; 20 MB cap; rate limits in memory (`moka`); teloxide patterns shared with checksen.

## 9. Integrations

- **`khmer lint`** and a **GitHub Action**: check Khmer strings in translation files (JSON, YAML, `.po`, `.arb`, `.strings`) for invalid, unnormalized and legacy text, with file and line in the output.
- **tantivy tokenizer** (`integrations/tantivy`): normalize + fold + split, for Rust search engines.
- **Upstream contributions:** offer normalization and folding to `charabia` (the tokenizer behind Meilisearch), so Khmer search improves where people already are.
- Later: a Postgres extension with `pgrx` for Khmer full-text search.

## 10. Tech stack

| Part | Choice | Why |
|---|---|---|
| Core | Rust stable, MSRV pinned, `#![forbid(unsafe_code)]`, `no_std` + `alloc` where practical | Same as khqr-rs; `no_std` keeps WASM small and allows embedded use. |
| Tables | Data files in `data/` with source and license headers, turned into Rust by `build.rs` (perfect hashing with `phf`) | Reviewable, cite-able, fast. |
| Office | `zip` + `quick-xml` | Pure Rust, WASM-friendly, streaming. |
| Numbers (option b) | `rustfst` | Runs Tha's compiled grammars. |
| Words (option) | `icu_segmenter` (ICU4X) | Khmer LSTM model, Unicode license. |
| CLI | `clap` | |
| WASM | `wasm-bindgen`, `wasm-pack`, `wasm-opt` | Same as khqr-wasm. |
| Python | PyO3 + maturin, abi3 wheels for Linux, macOS, Windows | `khmer` on PyPI is an unrelated package, so the name is `khmer-rs`. |
| Bot | `teloxide`, `tokio`, `moka` | Same as checksen. |
| Website | **SvelteKit 3 + Svelte 5 + TypeScript**, `adapter-static`, Vite, Tailwind CSS 4, Paraglide (messages) | Fully static, small bundles, file-based `/km` and `/en` routes, nothing to run on a server. |
| Website tests | Vitest, Playwright (including a mobile profile), Lighthouse CI for the budgets | |
| Hosting | Cloudflare Pages (website), existing VPS (bot) | Free. |
| CI | GitHub Actions | See §12. |

## 11. Licensing: decision needed

| Part | Source | License | Plan |
|---|---|---|---|
| `normalize`, `check`, confusables | UTN #61 khnormal (SIL Global), SIL `khmer-normalizer` | MIT | Port with credit; core stays MIT. |
| `numbers` | Tha | Apache-2.0 | Oracle; if its grammars are used (option b), add Apache NOTICE. |
| `split` | chamkho / ICU4X | Apache-2.0 / Unicode | Compatible. |
| **`legacy` tables** | **KhmerConverter `fontdata.xml`**, via seanghay's port | **LGPL-2.1** | **Decision needed, see below.** |

For the legacy tables there are two ways:

1. **Port KhmerConverter's tables into a separate crate, `khmer-legacy`, licensed LGPL-2.1-or-later.** Proven tables for 11 encodings, with their original tests. The core stays MIT. Everything we publish is open source, so the website and bot meet LGPL easily; closed-source users of `khmer-legacy` would have LGPL duties. **Recommended:** fastest and most reliable.
2. **Build new tables from the fonts themselves** (render every glyph of each freely distributed legacy font, map it by hand with a small labeling tool, have a native speaker review). Everything stays MIT, but it takes weeks per encoding and there's more risk of mistakes. KhmerConverter would be used only to report disagreements.

## 12. Quality

- **Golden tests** (`tests/golden/*.jsonl`: `input`, `expected`, `op`, `source`, `note`), run by Rust, WASM (Node) and Python in CI.
- **Differential tests** against khnormal (Python), SIL `khmer-normalizer` (TS), KhmerConverter (JS) and Tha (Python), run on corpora: Khmer Wikipedia and the FineWeb-2 Khmer subset (used for testing only, never shipped). Disagreements go to `tests/disagreements/` for native-speaker review and become golden cases either way.
- **Properties** (`proptest`): normalize is idempotent and never lengthens text; `fold(normalize(x)) == fold(x)`; `check(normalize(x))` reports no ordering errors; `read(say(n)) == n`; legacy round trip for text that is valid in both.
- **Rendering check** (tools, not CI): shape input and output with HarfBuzz (`rustybuzz`) and compare glyph sequences, which proves "renders the same" mechanically.
- **Fuzzing** (`cargo-fuzz`): every public function and the office reader.
- **Benchmarks** (`criterion`) and WASM size tracked in CI; regressions fail.
- **Real documents:** a set of legacy `.docx` and `.odt` files published with permission, with expected output checked by hand.
- **CI gate:** `cargo fmt --check`, `clippy -D warnings`, tests on Linux, macOS and Windows, WASM build and size budget, Python wheel build and tests, golden tests in every binding, web build, Vitest, Playwright and Lighthouse budgets.

## 13. Releases

- Workspace versioning as in khqr-rs; `CHANGELOG.md`; `RULES_VERSION` separate from crate versions.
- Release automation publishes crates, npm and PyPI wheels from a tag.
- Security policy (`SECURITY.md`) for the office reader.

## 14. Decided, my calls, open questions

**Decided by the author**
- A Khmer text toolkit in Rust, with a good website and a bot (10 December 2026).
- Public repo on the author's GitHub; plans live here.
- `CLAUDE.md` stays local: not pushed and not in `.gitignore` (it is in `.git/info/exclude`).

**My calls (open to change)**
- Names: repo `khmer-rs`, crate `khmer`, npm and PyPI `khmer-rs`.
- The stack in §10; SvelteKit 3 over Next.js because there's no server to run.
- Order: normalize and check first (the best-documented and most-used foundation), then the website, legacy fonts, documents, bot, numbers, words.
- `normalize` is render-preserving only; anything else is `fold` or an explicit fix.
- MIT for the core.

**Open questions for the author**
1. Legacy tables: LGPL crate (recommended) or new tables from the fonts? (§11)
2. Names for the website and bot.
3. A domain for the website, or a `pages.dev` subdomain to start?
