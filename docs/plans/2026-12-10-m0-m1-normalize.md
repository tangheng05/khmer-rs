# M0–M1: Foundations, normalize, check, fold — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A published-ready `khmer` crate that normalizes Khmer text exactly like the UTN #61 reference (`khnormal`), checks it like `khtest`, builds search keys (`fold`) and confusable skeletons, with a CLI and a differential test against the reference on Khmer Wikipedia.

**Architecture:** A Cargo workspace with `crates/khmer` (pure library) and `crates/khmer-cli`. `normalize` is a faithful port of SIL Global's MIT `khnormal` script, which is vendored in `tools/oracle/` and run as the differential oracle: wherever the port and the reference disagree, the reference wins unless a disagreement is written up in `docs/research.md`.

**Tech Stack:** Rust stable (cargo 1.99 locally), MSRV 1.88; `fancy-regex` (backtracking regex with look-ahead, same semantics as Python `re` for the shifter rules); `proptest`; `criterion`; `cargo-fuzz`; `clap`; Python via `uv` with the `regex` package for the oracle only.

**Spec:** [docs/design.md](../design.md) §5.1–5.5, §5.9, §12; [ROADMAP.md](../../ROADMAP.md) M0 and M1. Reference: `tools/oracle/khnormal.py` (copied in Task 2 from `sillsdev/khmer-character-specification/python/scripts/khnormal`).

## Global Constraints

- `crates/khmer`: `#![forbid(unsafe_code)]`, no network, no async, no I/O; must build for `wasm32-unknown-unknown`.
- License MIT. The port credits "Copyright (c) 2021-2024, SIL Global, MIT" in `crates/khmer/src/normalize.rs` and in `NOTICE`.
- Workspace metadata copied from khqr-rs: `edition = "2021"`, `rust-version = "1.88"`, `license = "MIT"`, `repository = "https://github.com/tangheng05/khmer-rs"`, `authors = ["Draxler <76139625+tangheng05@users.noreply.github.com>"]`, version `0.1.0`.
- `normalize` output must never be longer (in chars) than its input, and must leave every character outside U+1780–U+17DD, U+200C, U+200D byte-for-byte where it was (relative to Khmer syllables).
- Spans are **byte ranges into the input string** (`Range<usize>`), always on char boundaries.
- `RULES_VERSION = "1"`; bump it whenever any function's output changes.
- `CLAUDE.md` is never committed and never added to `.gitignore`.
- Commit messages: short, human, no co-author trailers.
- Don't run `cargo publish` (only `--dry-run`) without the author's go-ahead.

## Review Focus

1. **Mixed text** (Latin, emoji, URLs, CRLF, tabs around Khmer): everything that isn't Khmer comes out identical. Pinned in Task 4.
2. **Text that starts with a mark** (`"ា"`, a lone `"្"`, `"\u{200C}ក"`): no panic, nothing dropped; `normalize` passes it through and `check` reports it. Pinned in Tasks 4 and 6.
3. **Huge syllables** (one base followed by 100,000 marks, as pasted junk or attacks): finishes in under 1 s. Pinned in Task 4.
4. **Spans on multi-byte text**: `&input[change.range] == change.before` for every change and problem. Pinned in Tasks 4 and 6.
5. **Zero-width spaces between words** (U+200B, common in Khmer): kept by `normalize`, removed by `fold`. Pinned in Tasks 4 and 7.

---

## File structure

```
Cargo.toml                       workspace
NOTICE                           SIL Global MIT credit for the port
.github/workflows/ci.yml
crates/khmer/Cargo.toml
crates/khmer/src/lib.rs          re-exports, RULES_VERSION, Lang
crates/khmer/src/category.rs     Category enum + category(char)
crates/khmer/src/cluster.rs      syllable iterator (reference's syllable scan)
crates/khmer/src/normalize.rs    port of khnormal + Change list
crates/khmer/src/patterns.rs     the reference's regex fragments (khres), expanded once
crates/khmer/src/check.rs        port of khtest + Problem list
crates/khmer/src/fold.rs         search key
crates/khmer/src/confusable.rs   skeleton() from UTN #61 tables
crates/khmer/data/confusables.tsv
crates/khmer/examples/lines.rs   stdin lines → op → stdout lines (for the oracle diff)
crates/khmer/tests/golden.rs     runs tests/golden/*.jsonl
crates/khmer/tests/properties.rs
crates/khmer/benches/normalize.rs
crates/khmer/fuzz/               cargo-fuzz targets
crates/khmer-cli/src/main.rs
tests/golden/normalize.jsonl     SIL fixtures (MIT) + our own cases
tests/golden/check.jsonl
tests/golden/fold.jsonl
tests/golden/LICENSE-SIL.md
tools/oracle/khnormal.py         vendored reference (MIT)
tools/oracle/run.py              JSONL in → reference outputs
tools/oracle/diff.py             compares `examples/lines` with the reference
tools/corpus/fetch.py            Khmer Wikipedia → corpus/km.txt (gitignored)
```

---

### Task 1: Workspace, CI and character categories

**Files:**
- Create: `Cargo.toml`, `NOTICE`, `.github/workflows/ci.yml`, `crates/khmer/Cargo.toml`, `crates/khmer/src/lib.rs`, `crates/khmer/src/category.rs`
- Modify: `.gitignore` (add `/corpus`, `crates/khmer/fuzz/target`, `crates/khmer/fuzz/corpus`, `crates/khmer/fuzz/artifacts`)

**Interfaces:**
- Produces: `khmer::Category` (`#[repr(u8)]`, `Ord`) with variants in the reference's order and values: `Other = 0, Base = 1, Robat = 2, Coeng = 3, Shift = 4, Zwnj = 5, VPre = 6, VBelow = 7, VAbove = 8, VPost = 9, Ms = 10, Mf = 11, ZwjCoeng = 12`; `pub fn category(c: char) -> Category`; `pub enum Lang { Km, Xhm }` (`Default = Km`); `pub const RULES_VERSION: &str = "1"`.

- [ ] **Step 1: Write the failing tests** in `category.rs`:

```rust
#[test] fn bases() { for c in ['\u{1780}', '\u{17A2}', '\u{17A5}', '\u{17B3}'] { assert_eq!(category(c), Category::Base) } }
#[test] fn deprecated_are_other() { for c in ['\u{17A3}', '\u{17A4}', '\u{17B4}', '\u{17B5}'] { assert_eq!(category(c), Category::Other) } }
#[test] fn marks() {
    assert_eq!(category('\u{17B6}'), Category::VPost);
    assert_eq!(category('\u{17B7}'), Category::VAbove); assert_eq!(category('\u{17BA}'), Category::VAbove);
    assert_eq!(category('\u{17BB}'), Category::VBelow); assert_eq!(category('\u{17BD}'), Category::VBelow);
    assert_eq!(category('\u{17BE}'), Category::VPre);   assert_eq!(category('\u{17C5}'), Category::VPre);
    assert_eq!(category('\u{17C6}'), Category::Ms);     assert_eq!(category('\u{17C7}'), Category::Mf);
    assert_eq!(category('\u{17C8}'), Category::Mf);     assert_eq!(category('\u{17C9}'), Category::Shift);
    assert_eq!(category('\u{17CA}'), Category::Shift);  assert_eq!(category('\u{17CB}'), Category::Ms);
    assert_eq!(category('\u{17CC}'), Category::Robat);  assert_eq!(category('\u{17CD}'), Category::Ms);
    assert_eq!(category('\u{17D1}'), Category::Ms);     assert_eq!(category('\u{17D2}'), Category::Coeng);
    assert_eq!(category('\u{17D3}'), Category::Ms);     assert_eq!(category('\u{17D4}'), Category::Other);
    assert_eq!(category('\u{17DC}'), Category::Other);  assert_eq!(category('\u{17DD}'), Category::Ms);
}
#[test] fn joiners_and_others() {
    assert_eq!(category('\u{200C}'), Category::Zwnj); assert_eq!(category('\u{200D}'), Category::ZwjCoeng);
    for c in ['a', '\u{200B}', '\u{17E0}', '\u{19E0}', '😀'] { assert_eq!(category(c), Category::Other) }
}
```

- [ ] **Step 2: Run** `cargo test -p khmer category` — expected: FAIL (`category` not defined).
- [ ] **Step 3: Implement** `category(c: char) -> Category` as a `match` on code-point ranges, copied from the `categories` table in the reference. Set up the workspace (members `crates/*`), `rust-toolchain.toml`/`rustfmt.toml` already exist. `NOTICE` names SIL Global's MIT reference implementation and links UTN #61.
- [ ] **Step 4: Run** `cargo test -p khmer` — expected: PASS.
- [ ] **Step 5: CI** `.github/workflows/ci.yml`: on push to `main` and PRs, matrix `ubuntu-latest, macos-latest, windows-latest`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; plus one Ubuntu job `rustup target add wasm32-unknown-unknown && cargo build -p khmer --target wasm32-unknown-unknown`. Run the same commands locally; all pass.
- [ ] **Step 6: Commit** `git commit -m "Set up the workspace and Khmer character categories"`

---

### Task 2: Reference oracle, golden data and corpus

**Files:**
- Create: `tools/oracle/khnormal.py`, `tools/oracle/run.py`, `tools/corpus/fetch.py`, `tests/golden/normalize.jsonl`, `tests/golden/check.jsonl`, `tests/golden/fold.jsonl`, `tests/golden/LICENSE-SIL.md`

**Interfaces:**
- Produces: golden line format `{"op": "normalize"|"check"|"fold"|"skeleton", "lang": "km"|"xhm", "input": str, "expected": str | null, "source": str, "note"?: str}` (one JSON object per line; for `check`, `expected` is the reference's `khtest` output: `null` when the text passes, otherwise the text with `◌` inserted where a base is missing and `!c!` around invalid chars). `tools/oracle/run.py` reads that format on stdin (ignoring `expected`) and writes `{"output": ...}` per line, calling `khnormal(input, lang)`, or for `check` `khtest(input, lang)` returning `null` on pass, else the reference's marked string. `corpus/km.txt`: one line of text per line, each containing at least one char in U+1780–U+17FF.

- [ ] **Step 1: Vendor the reference.** `gh api repos/sillsdev/khmer-character-specification/contents/python/scripts/khnormal --jq .content | base64 -d > tools/oracle/khnormal.py`. Keep its copyright header. Don't edit it.
- [ ] **Step 2: Convert SIL's fixtures** (`sillsdev/khmer-normalizer` `test/fixtures/bad.txt` and `good.txt`, CRLF or LF, line i of bad → line i of good) into `tests/golden/normalize.jsonl` with `source: "sillsdev/khmer-normalizer fixtures (MIT)"`. Copy that repo's `LICENSE.md` to `tests/golden/LICENSE-SIL.md`. Skip empty lines.
- [ ] **Step 3: Write `run.py`** and check it agrees with the fixtures: `uv run --with regex python tools/oracle/run.py < tests/golden/normalize.jsonl` — expected: every `output` equals that line's `expected` (print a count of mismatches; must be 0). If not 0, stop and report: the fixtures and the reference disagree.
- [ ] **Step 4: Add our own golden cases** to `normalize.jsonl` (`source: "khmer-rs"`), with `expected` produced by `run.py`, not by hand: `"Hello ខ្មែរ 👋\r\nabc"`; `"ា"`; `"្"`; `"\u{200C}ក"`; `"ខ្មែរ\u{200B}ភាសា"`; a coeng-da word `"ស្ដី"`; robat `"ធម៌"`; a `lang: "xhm"` case. Add `check.jsonl` cases from `run.py` for: a valid word, `"ា"`, `"ខែ្មរ"`, `"\u{17A3}"`.
- [ ] **Step 5: Write `fetch.py`**: download `https://dumps.wikimedia.org/kmwiki/latest/kmwiki-latest-pages-articles.xml.bz2` (stream with `urllib`, decompress with `bz2`), keep lines containing a Khmer char, strip XML tags, dedupe, write at most 200,000 lines to `corpus/km.txt`. Run it: `uv run python tools/corpus/fetch.py` — expected: `corpus/km.txt` exists with > 50,000 lines. `corpus/` stays out of git (CC BY-SA, testing only).
- [ ] **Step 6: Commit** `git commit -m "Add the reference oracle, golden cases and corpus script"`

---

### Task 3: Syllable clusters

**Files:**
- Create: `crates/khmer/src/cluster.rs`

**Interfaces:**
- Consumes: `category`.
- Produces: `pub fn clusters(text: &str) -> Clusters<'_>` (an `Iterator<Item = Cluster<'_>>`); `pub struct Cluster<'a> { pub text: &'a str, pub start: usize, pub syllable: bool }` where `syllable` is true when the cluster starts with a Base. Also `pub(crate) fn categories(text: &str) -> Vec<(usize, char, Category)>` applying the reference's re-categorization.

The scan, exactly as the reference: categorize every char; then for each position i ≥ 1, if the previous char is U+200D or U+17D2 and this char's category is Base or Coeng, this char takes the **previous char's (already updated) category**. A syllable starts at a Base and extends while the next category's value is greater than `Base`. Every other char is its own non-syllable cluster.

- [ ] **Step 1: Write the failing tests:**

```rust
fn parts(s: &str) -> Vec<(&str, bool)> { clusters(s).map(|c| (c.text, c.syllable)).collect() }
#[test] fn word() { assert_eq!(parts("ខ្មែរ"), vec![("ខ្មែ", true), ("រ", true)]); }
#[test] fn mixed() { assert_eq!(parts("a ក"), vec![("a", false), (" ", false), ("ក", true)]); }
#[test] fn leading_mark() { assert_eq!(parts("ាក"), vec![("ា", false), ("ក", true)]); }
#[test] fn coeng_consonant_joins() { assert_eq!(parts("ស្ត្រី"), vec![("ស្ត្រី", true)]); }
#[test] fn covers_input() { let s = "Hi ខ្មែរ\u{200B}ភាសា 👋"; assert_eq!(clusters(s).map(|c| c.text).collect::<String>(), s); }
#[test] fn starts_are_offsets() { let s = "aខ"; assert!(clusters(s).all(|c| &s[c.start..c.start + c.text.len()] == c.text)); }
```

- [ ] **Step 2: Run** `cargo test -p khmer cluster` — expected: FAIL.
- [ ] **Step 3: Implement** the iterator with no allocation per cluster (walk `char_indices`, keeping the previous char and its updated category).
- [ ] **Step 4: Run** — expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Split text into Khmer syllables"`

---

### Task 4: `normalize`, ported from khnormal

**Files:**
- Create: `crates/khmer/src/patterns.rs`, `crates/khmer/src/normalize.rs`, `crates/khmer/tests/golden.rs`

**Interfaces:**
- Consumes: `categories`, `Lang`.
- Produces:
  - `pub fn normalize(text: &str) -> String` (= `normalize_with(text, Lang::Km).text`)
  - `pub fn normalize_with(text: &str, lang: Lang) -> Normalized`
  - `pub struct Normalized { pub text: String, pub changes: Vec<Change> }`
  - `pub struct Change { pub range: Range<usize>, pub before: String, pub after: String, pub reasons: Vec<Reason> }` (one per syllable that changed; `range` indexes the input)
  - `pub enum Reason { Reordered, InvisibleRemoved, VowelSequence, ShifterFromU, CoengRoOrder, CoengDaToTa }`
  - `patterns.rs`: `pub(crate)` fragments `B, NON_RO, NON_BA, S1, S2, VA, VAS, VB, STRONG, NSTRONG, COENG, MS` as `&'static str` built with `concat!` from the reference's `khres` (verbose whitespace and comments removed), plus `pub(crate) static` compiled `fancy_regex::Regex`es via `std::sync::LazyLock`.

**The port, step by step from `khnormal()`:** (1) for `Lang::Xhm` only, insert U+200D before each `[17B6-17C5] 17D2`; (2) categorize with re-categorization; (3) for each syllable, stable-sort its chars by `(category, position)`; (4) apply these replacements to the sorted syllable, in this order: `(200D?17D2)[17D2 200C 200D]+ → $1` (InvisibleRemoved); `17BE 17B6 → 17C4 17B8`, `17C1 ([17BB-17BD]?) 17B8 → 17BE $1`, `17C1 ([17BB-17BD]?) 17B6 → 17C4 $1`, `(17BE)(17BB) → $2$1` (VowelSequence); `((?:STRONG)[17C1-17C5]?) 17BB (?=VA|17D0) → $1 17CA` then the same with `NSTRONG → 17C9` (ShifterFromU); `(17D2 179A)(17D2 [1780-17B3]) → $2$1` (CoengRoOrder); `(17D2) 178A → $1 178F` (CoengDaToTa).
  - Port the reference's `S1`/`S2` sets **exactly as written**, including that `S2` contains U+1780. If they look linguistically wrong, note it in `docs/research.md` under "Upstream questions"; don't change them.
  - The reference's three lunar-date replacements are **not ported**: digits (17E0–17E9) and U+17D4 are category Other, so they can never be inside a syllable and the rules never fire. The differential test in Task 5 confirms this.
  - `Reordered` is recorded when the sort changed the order.

- [ ] **Step 1: Write the failing tests** in `normalize.rs`:

```rust
#[test] fn valid_word_unchanged() { assert_eq!(normalize("ខ្មែរ"), "ខ្មែរ"); }
#[test] fn vowel_before_coeng() { let n = normalize_with("ខែ្មរ", Lang::Km); assert_eq!(n.text, "ខ្មែរ"); assert_eq!(n.changes[0].reasons, vec![Reason::Reordered]); }
#[test] fn coeng_da_to_ta() { assert_eq!(normalize("ស្ដី"), "ស្តី"); }
#[test] fn mixed_text_untouched() { let s = "Hello ខ្មែរ 👋\r\n\tabc https://x.y"; assert_eq!(normalize(s), s); }
#[test] fn leading_marks_pass_through() { for s in ["ា", "្", "\u{200C}ក"] { assert_eq!(normalize(s), s); } }
#[test] fn zwsp_kept() { assert_eq!(normalize("ខ្មែរ\u{200B}ភាសា"), "ខ្មែរ\u{200B}ភាសា"); }
#[test] fn never_longer() { let s = "ខែ្មរ ស្ដី ស៊ីស៊ី"; assert!(normalize(s).chars().count() <= s.chars().count()); }
#[test] fn spans_slice_input() { let s = "a ខែ្មរ b ស្ដី"; for c in normalize_with(s, Lang::Km).changes { assert_eq!(&s[c.range.clone()], c.before); } }
#[test] fn huge_syllable_is_fast() {
    let s = format!("ក{}", "\u{17B6}\u{17BB}".repeat(50_000));
    let t = std::time::Instant::now(); let _ = normalize(&s); assert!(t.elapsed().as_secs_f32() < 1.0);
}
```

  and `tests/golden.rs`: read every `tests/golden/*.jsonl` line with `op == "normalize"`; assert `normalize_with(input, lang).text == expected`, reporting the failing line's `source` and input as hex code points.

- [ ] **Step 2: Run** `cargo test -p khmer normalize && cargo test -p khmer --test golden` — expected: FAIL.
- [ ] **Step 3: Implement.** Add `fancy-regex` (default features off, enable only what compiles to WASM). Build fragments once; each syllable is processed on a small `String`.
- [ ] **Step 4: Run** both — expected: PASS, including every SIL fixture.
- [ ] **Step 5: Commit** `git commit -m "Port khnormal to Rust"`

---

### Task 5: Differential test against the reference

**Files:**
- Create: `crates/khmer/examples/lines.rs`, `tools/oracle/diff.py`, `tests/disagreements/README.md`

**Interfaces:**
- Consumes: `normalize_with` (and later `check`).
- Produces: `cargo run -p khmer --release --example lines -- <op> [--lang km|xhm]` reads UTF-8 lines on stdin and prints one result line per input line (`normalize`: the text; `check`: `mark()`'s output, or `ok` for `None`). `diff.py --op normalize --lang km corpus/km.txt` runs both sides, prints counts and the first 50 disagreements as code-point hex, and writes them all to `tests/disagreements/<op>-<lang>.tsv` (gitignored unless reviewed). Exit code 1 on any disagreement.

- [ ] **Step 1: Write `lines.rs` and `diff.py`.** `diff.py` imports `khnormal` and `khtest` from `tools/oracle/khnormal.py` directly (not via its CLI, which drops comment and empty lines).
- [ ] **Step 2: Run** `uv run --with regex python tools/oracle/diff.py --op normalize --lang km corpus/km.txt` — expected: `0 disagreements in N lines`. For each disagreement, fix the port. If you are sure the reference is wrong, write it up in `docs/research.md` "Upstream questions" and add the case to `tests/disagreements/accepted.jsonl` (which `diff.py` skips); this needs the author's review.
- [ ] **Step 3: Run** the same with `--lang xhm` — expected: 0 disagreements.
- [ ] **Step 4: Commit** `git commit -m "Compare normalize with the reference on Khmer Wikipedia"`

---

### Task 6: `check`, ported from khtest

**Files:**
- Create: `crates/khmer/src/check.rs`
- Modify: `crates/khmer/examples/lines.rs` (add `check`), `tools/oracle/diff.py` (add `--op check`), `crates/khmer/tests/golden.rs` (add `check`)

**Interfaces:**
- Consumes: `patterns`, `Lang`.
- Produces: `pub fn check(text: &str, lang: Lang) -> Vec<Problem>`; `pub struct Problem { pub range: Range<usize>, pub kind: ProblemKind }`; `pub enum ProblemKind { MissingBase, Invalid, Deprecated(char) }`; `pub(crate) fn mark(text: &str, problems: &[Problem]) -> Option<String>` rendering problems the way `khtest` does (`None` when there are no `MissingBase`/`Invalid` problems; `Deprecated` is ignored), used by the golden runner and `examples/lines.rs`.

**Semantics:** walk the text as `khtest` does: at each position, try to match one syllable `B 17CC? COENG? SHIFT? V MS? [17C7 17C8]?` (`Lang::Xhm`: `SHIFTX`, `VX`, `MSX`, `FCOENG?`), or a single deprecated char `[17A3 17A4 17B4 17B5]`, or any single char outside 1780–17D2. On failure, if prefixing U+25CC would match, the span up to the reference's `m.end(1) - 1` is `MissingBase` (a dotted circle would appear); otherwise that one char is `Invalid`. `SHIFT`'s variable-length look-behind `(?<=STRONG)` is evaluated as "some suffix of the text already matched in this syllable matches `STRONG`" (an end-anchored regex on that prefix). `Deprecated` is **our addition**, reported for U+17A3, 17A4, 17B4, 17B5 and 17D8 even though khtest accepts them; the differential test compares only `MissingBase` and `Invalid` spans with the reference's `!c!` and `◌` marks.

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn valid() { assert!(check("ខ្មែរ ភាសា abc", Lang::Km).is_empty()); }
#[test] fn leading_vowel() { assert_eq!(check("ា", Lang::Km)[0].kind, ProblemKind::MissingBase); }
#[test] fn unnormalized_order_fails() { assert!(!check("ខែ្មរ", Lang::Km).is_empty()); assert!(check(&normalize("ខែ្មរ"), Lang::Km).is_empty()); }
#[test] fn deprecated() { assert_eq!(check("ឣ", Lang::Km)[0].kind, ProblemKind::Deprecated('\u{17A3}')); }
#[test] fn spans_slice_input() { let s = "a ា ខែ្មរ"; for p in check(s, Lang::Km) { assert!(s.is_char_boundary(p.range.start) && s.is_char_boundary(p.range.end)); } }
```

  plus the `check` cases in `tests/golden/check.jsonl`.
- [ ] **Step 2: Run** `cargo test -p khmer check` — expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** tests — PASS; then `diff.py --op check --lang km corpus/km.txt` on both raw and normalized corpus lines — expected: 0 disagreements.
- [ ] **Step 5: Commit** `git commit -m "Port khtest as check"`

---

### Task 7: `fold`, `skeleton`, properties and fuzzing

**Files:**
- Create: `crates/khmer/src/fold.rs`, `crates/khmer/src/confusable.rs`, `crates/khmer/data/confusables.tsv`, `crates/khmer/tests/properties.rs`, `crates/khmer/fuzz/fuzz_targets/{normalize,check,fold}.rs`

**Interfaces:**
- Consumes: `normalize`.
- Produces: `pub fn fold(text: &str, options: FoldOptions) -> String`; `#[derive(Default)] pub struct FoldOptions { pub ascii_digits: bool }`; `pub fn skeleton(text: &str) -> String`; `pub fn confusable(a: &str, b: &str) -> bool` (= `skeleton(a) == skeleton(b)`).

**`fold`:** `normalize`, then `17A3 → 17A2`, `17A4 → 17A2 17B6`, `17D8 → 17D4 179B 17D4`, delete `17B4 17B5 200B 200C 200D 00AD`, and if `ascii_digits` map `17E0–17E9 → 0–9`.

**`skeleton`:** `fold` with `ascii_digits: true`, then replace from `confusables.tsv` (columns: `source_hex`, `target_hex`, `note`; header names UTN #61 V2 "Intentional confusable mappings" and "Other confusables"), longest source first, repeated until nothing changes. Rows (hex, source → target):

```
1791 17D2 17A1 → 17A1        1791 17D2 1794 → 17A1        17D2 17A1 → 17D2 1794
17C8 → 003A                  17BE 17D2 1799 → 17BF        17D2 1799 17BE → 17BF
17C1 17D2 1799 → 17C0        17AB → 1794 17D2 1789        17AD 17B6 → 1789
17AE 17B6 → 1789             1796 17B6 17D2 1789 → 1789   17AD → 1796 17D2 1789
17B0 → 1796 17D2 178B        17D2 1792 → 17D2 178B        17AA → 17B1
17B3 → 17B1                  17A7 17B7 → 17B1             17A7 17CC → 17B1
17A7 17CD → 17B1             17A7 17CA → 17A8             17A7 17D1 → 17A8
1789 17D2 179C → 1796 17D2 179C 17B6                      17E8 17D3 → 19E0
```

(Check each row against the PDF tables while transcribing; the PDF text extraction is noisy.)

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn fold_removes_invisibles() { assert_eq!(fold("ខ្មែរ\u{200B}ភាសា", FoldOptions::default()), "ខ្មែរភាសា"); }
#[test] fn fold_deprecated() { assert_eq!(fold("\u{17A3}", FoldOptions::default()), "\u{17A2}"); }
#[test] fn fold_digits() { assert_eq!(fold("១២៣", FoldOptions { ascii_digits: true }), "123"); }
#[test] fn coeng_da_and_ta_fold_together() { assert_eq!(fold("ស្ដី", FoldOptions::default()), fold("ស្តី", FoldOptions::default())); }
#[test] fn lookalikes() { assert!(confusable("ទ្ប", "ឡ")); assert!(confusable("ឪ", "ឱ")); assert!(!confusable("ក", "ខ")); }
```

  and in `tests/properties.rs` with `proptest`, over strings drawn from U+1780–U+17FF, U+200B–U+200D, ASCII and a few emoji:
  `normalize(normalize(x)) == normalize(x)`; `normalize(x).chars().count() <= x.chars().count()`; `fold(normalize(x)) == fold(x)`; `skeleton(skeleton(x)) == skeleton(x)`; non-Khmer chars of `x` appear in `normalize(x)` in the same order.
- [ ] **Step 2: Run** `cargo test -p khmer fold confusable && cargo test -p khmer --test properties` — expected: FAIL.
- [ ] **Step 3: Implement**; `confusables.tsv` is embedded with `include_str!` and parsed once (`LazyLock`).
- [ ] **Step 4: Run** — expected: PASS. If the idempotence property fails for `normalize`, compare the case with the reference (`run.py`): if the reference is also not idempotent there, record it in "Upstream questions" and restrict the property's generator, saying why in a one-line comment.
- [ ] **Step 5: Fuzz.** `cargo +nightly fuzz run normalize -- -max_total_time=300` (same for `check`, `fold`) — expected: no crashes. Targets assert the "never longer" and "spans on char boundaries" invariants.
- [ ] **Step 6: Commit** `git commit -m "Add fold, confusable skeletons and property tests"`

---

### Task 8: CLI, benchmarks and release prep

**Files:**
- Create: `crates/khmer-cli/Cargo.toml` (package `khmer-cli`, binary `khmer`), `crates/khmer-cli/src/main.rs`, `crates/khmer/benches/normalize.rs`, `CHANGELOG.md`
- Modify: `README.md` (usage), `ROADMAP.md` (tick M0/M1; drop the TypeScript oracle line: the Python reference is the oracle)

**Interfaces:**
- Consumes: `normalize_with`, `check`, `fold`, `skeleton`, `Lang`, `RULES_VERSION`.
- Produces: `khmer normalize|check|fold|skeleton [FILE...] [--lang km|xhm] [--ascii-digits] [--json]`. Reads files or stdin, writes stdout. `check` exits 1 when any problem is found and prints `path:line:col: kind` (col in chars); `--json` prints one JSON object per input line. `khmer --version` prints the crate version and `rules 1`.

- [ ] **Step 1: Write failing integration tests** with `assert_cmd`: `echo "ខែ្មរ" | khmer normalize` prints `ខ្មែរ`; `printf "ា\n" | khmer check` exits 1 and prints `-:1:1: missing base`; `khmer check` on valid input exits 0 with no output; `khmer --version` contains `rules 1`.
- [ ] **Step 2: Run** `cargo test -p khmer-cli` — expected: FAIL.
- [ ] **Step 3: Implement** with `clap` (derive).
- [ ] **Step 4: Run** — expected: PASS.
- [ ] **Step 5: Benchmarks.** `criterion` bench normalizing the first 10,000 corpus lines (skip with a message if `corpus/km.txt` is missing). Record MB/s in `CHANGELOG.md` under 0.1.0.
- [ ] **Step 6: Gate.** `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo build -p khmer --target wasm32-unknown-unknown --release && cargo publish -p khmer --dry-run` — all pass. Report the release `.wasm` size of a minimal `cdylib` wrapper if easy; otherwise note it for M2.
- [ ] **Step 7: Commit** `git commit -m "Add the khmer CLI"`, push, confirm CI is green, then **ask the author** before `cargo publish -p khmer`.
