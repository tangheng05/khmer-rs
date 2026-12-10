# Research notes

What was found while designing khmer-rs (10 December 2026), with sources. Re-check before relying on any of it.

## Khmer encoding (UTN #61)

- [Unicode Technical Note #61, Khmer Encoding Structure V2](https://unicode.org/notes/tn61/utn61-Khmer_Encoding_Structure_V2.pdf) (Martin Hosken, SIL) defines one orthographic syllable structure for Khmer, written as regular expressions, and includes a **reference implementation under the MIT license** (`khnormal` to normalize, `khtest` to validate). Earlier versions: [V1](https://www.unicode.org/notes/tn61/utn61-Khmer_Encoding_Structure_V1.pdf), [L2/21-241](https://www.unicode.org/L2/L2021/21241-khmer-structure.pdf), [L2/22-290](https://www.unicode.org/L2/L2022/22290-khmer-encoding.pdf).
- Only U+17D2 (coeng, CCC 9) and U+17DD (atthacan, CCC 230) have non-zero combining classes, so NFC does not reorder Khmer.
- khnormal's categories in sort order: Base, Robat, Coeng, Shift, ZWNJ, pre-vowel, below vowel, above vowel, post vowel, modifying sign, final sign, final-coeng ZWJ. It sorts each syllable by category, collapses repeated invisible characters, replaces "do not use" vowel sequences (`17C1 17B8` → `17BE`, `17C1 17B6` → `17C4`, `17BE 17B6` → `17C4 17B8`), and applies consonant-shifter rules that depend on series-1/series-2 context. Its output never grows and renders the same as the input. It does not fix spelling.
- Robat is stored right after the base; a consonant + robat equals ro + coeng consonant.
- Coeng ro sorts after other coengs (fonts don't distinguish the two orders).
- **Coeng ta vs coeng da** look identical in modern Khmer and are often mistyped. UTN #61 recommends storing both as coeng ta (`17D2 178F`) for Modern Khmer and says keyboards should only output coeng ta.
- Deprecated or discouraged: `17A3` → `17A2`, `17A4` → `17A2 17B6`, `17D8` → `17D4 179B 17D4`, and `17B4`/`17B5`. UTN #61 lists intentional and other confusables (for example `1791 17D2 1794` ទ្ប vs `17A1` ឡ, `17AA` ឪ vs `17B1` ឱ) and asks that they be added to UTS #39.
- Yuukaleapintu (ៈ) is confused with colon; Khmer users put a space before a colon to tell them apart.
- The spec is still evolving, with a transition plan (a future `khm1` shaping tag), so normalization output needs a version.

## Existing tools

- [sillsdev/khmer-normalizer](https://github.com/sillsdev/khmer-normalizer): TypeScript/npm and a CLI implementing the L2/22-290 structure; modern (`km`) and Middle Khmer (`xhm`); `--fail` highlights what it cannot regularize. **MIT** (LICENSE.md, SIL International).
- [seanghay/khmer-unicode-converter](https://github.com/seanghay/khmer-unicode-converter): a TypeScript port of [olivierberten/KhmerConverter](https://github.com/olivierberten/KhmerConverter), tables generated from KhmerConverter's `fontdata.xml`, validated with the original tests. Encodings: abc, abc-zwsp, abc2, abc3, baidok, fk, kaohkong, khek, limon, rasmei, truth; both directions; legacy side is byte-based (cp1252). **LGPL-2.1** per GitHub (the README says GPL-2.0-or-later; KhmerConverter is LGPL-2.1). No `.docx` support.
- [Tha](https://pypi.org/project/tha/) ([paper](https://arxiv.org/pdf/2609.30984)): weighted finite-state text normalization **and** inverse normalization for Khmer, Apache-2.0; agrees with Google's Khmer test suite on all 274 cardinals up to one spelling variant. The paper notes NeMo and WeTextProcessing do not support Khmer.
- [Trey314159/KhmerSyllableReordering](https://github.com/Trey314159/KhmerSyllableReordering): syllable reordering for search (Java, Perl, Python), deliberately more aggressive than display normalization; the Java version is an Elasticsearch filter in Wikimedia's search-extra plugin.
- Rust word splitting: [chamkho](https://crates.io/crates/chamkho) (Apache-2.0, v1.5.0), [khmercut](https://lib.rs/crates/khmercut), charabia's Khmer segmenter, [wordcut-engine](https://codeberg.org/mekong-lang/wordcut-engine) (LGPL-2.1).
- [ICU4X](https://icu4x.unicode.org/2_1/tsdoc/classes/WordSegmenter.html) `WordSegmenter` uses an **LSTM model for Khmer**, Burmese, Lao and Thai (moved from dictionaries to cut data size). No published size for the Khmer model; measure it.
- Spell checking: SBBIC Khmer hunspell dictionary (GPLv3, packaged as `hunspell-km`), KhmerOS extension (LGPL-3), khspell (LGPL-2).
- Lunar calendar: [momentkh](https://github.com/ThyrithSor/momentkh) (MIT), Chhankitek ports in PHP, Dart and Java, `khmerdate` on PyPI. Out of scope.
- Romanization: UNGEGN (BGN/PCGN), Geographic Department, ALA-LC (2012). Not reversible. Out of scope.
- Collation: CLDR has a Khmer tailoring (earlier versions marked preliminary).

## Legacy fonts

- The Limon family (1994, Sath SokhaMony and Chhit WornNarith): F1–F7, R1–R5, S1–S7, plus LmnTT variants, freely distributed by the Cambodian government ([Luc Devroye](https://luc.devroye.org/fonts-43168.html), [khmerfonts.info](https://www.khmerfonts.info/fontinfo.php?font=387)).
- KhmerOS published [ABC and Limon to Unicode converters v1.9](https://sourceforge.net/projects/khmer/files/Legacy-Unicode%20Converters/ABC%20and%20Limon%20font%20to%20Unicode%20Converters%20v1.9/).
- Each font family needs its own table, and some legacy glyphs are pieces of a vowel with no Unicode equivalent, so conversion must combine pieces.
- People still need Unicode → Limon for software like AutoCAD ([example](https://sonacademy.blogspot.com/2024/07/khmer-unicode-to-limon-font-for-autocad.html)).

## Word documents

- Word chooses the complex-script font (`w:rFonts w:cs`) when a run has `w:cs` or `w:rtl` ([MS-OI29500](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/aef3c9a6-5d6c-434b-90b7-85e761fd8e62)); Khmer needs explicit `cs` fonts, and complex-script size (`w:szCs`) for the size to survive ([OpenOffice bug 46089](https://bz-he-de.apache.org/ooo/show_bug.cgi?id=46089)). Word's default font for every slot is Times New Roman.
- Converted documents need the font installed where they are opened; renderers substitute fonts otherwise ([Aspose forum](https://forum.aspose.com/t/foreign-language-khmer-font-not-coverting-to-pdf-from-word/287090)).

## Website platform

- SvelteKit 3 is the current major version (October 2026) ([Svelte blog](https://svelte.dev/blog)).
- The [Web Share Target API](https://developer.chrome.com/docs/capabilities/web-apis/web-share-target) lets an installed PWA receive shared files on Android (manifest `share_target`, POST multipart, handled by the service worker).
- Telegram Mini Apps use a normal file input inside the webview; some Android builds had bugs with `multiple` and camera capture ([Telegram bug tracker](https://bugs.telegram.org/c/33777)).
- Open Khmer fonts: Kantumruy Pro, Battambang, Siemreap (OFL; Siemreap has only Khmer glyphs, so it needs a Latin partner), Noto Sans/Serif Khmer ([Fontsource](https://fontsource.org/fonts/kantumruy-pro/about)).
- [W3C Khmer layout requirements](https://www.w3.org/TR/khmr-lreq/) and the [Khmer gap analysis](https://www.w3.org/TR/2024/DNOTE-khmr-gap-20240710/): ZWSP may separate words but is used inconsistently.

## Data for testing (not shipped)

- Khmer Wikipedia dumps (CC BY-SA), the FineWeb-2 Khmer subset (used to train the Bayon model), and the [Khmer Word Search paper](https://arxiv.org/abs/2112.08918) for search cases.

## Upstream questions

Places where we think the reference (`tools/oracle/khnormal.py`) may be wrong. khmer-rs ports it as written until the author decides.

1. **Middle Khmer final coeng is marked in the wrong place.** For `lang="xhm"`, `khnormal` runs `re.sub(r"([ា-ៅ]្)", "‍\\1", txt)`, which puts U+200D *before the vowel*. `FCOENG` in `khtest` expects U+200D directly before the coeng, and the re-categorization (base after U+200D or U+17D2 takes the previous category) only keeps a final coeng after the vowel when U+200D comes after the vowel. Result: `1780 17B6 17D2 1784` (កា្ង) normalizes to `1780 17D2 1784 17B6 200D`, which moves the final coeng before the vowel and renders differently. The replacement was probably meant to be `"\\1"` split as vowel, `200D`, coeng.
2. **U+200D captures the next base.** `khnormal` gives a base or coeng that follows U+200D or U+17D2 the previous character's category. After U+200D that is the final-coeng category, the highest, so the base joins the syllable and is sorted to its end. Sorting also moves U+200D itself to the end of its syllable, where it can then sit before the next base. `1780 200D 17B6 1780 17B6` (ក‍ាកា) becomes `1780 17B6 200D 1780 17B6`, and normalizing that again gives `1780 17B6 17B6 200D 1780`: the second ក moves each time, so the output renders differently and `khnormal` is not idempotent on text with U+200D. Probably only U+200D followed by U+17D2 (a Middle Khmer final coeng) was meant to be re-categorized this way. khmer-rs's idempotence property tests leave out U+200D.
3. **The shifter rule can leave a shifter after a pre-base vowel.** The -u → shifter rule matches `STRONG [17C1-17C5]? 17BB (?=VA|17D0)` on the already sorted syllable and keeps the pre-base vowel in place, so it writes the shifter (category Shift) after the pre-base vowel (category VPre). Normalizing again sorts the shifter in front: `1780 17C1 17BB 17B7` → `1780 17C1 17CA 17B7` → `1780 17CA 17C1 17B7`. Both outputs differ, so `khnormal` is not idempotent here. The `17BE 17BB` swap does the same: `1780 17BB 17BE 17BB` → `1780 17CA 17BE 17BB` → `1780 17CA 17BB 17BE`. Sorting once more after the replacements would fix it. khmer-rs's `normalize` idempotence property leaves out a pre-base vowel (17BE–17C5) together with U+17BB.
4. **Vowel rules run in a fixed order, once.** `17BE 17B6 → 17C4 17B8` runs before `17C1 17B8 → 17BE`, so `1780 17C1 17B8 17B6` becomes `1780 17BE 17B6`, which the first rule would have replaced; a second run gives `1780 17C4 17B8`. The `17BE 17BB` swap has the same problem: `1780 17B6 17BB 17BE` → `1780 17CA 17BE 17B6` → `1780 17CA 17C4 17B8`. Running the vowel rules until nothing changes would fix it. khmer-rs's `normalize` idempotence property leaves out 17C1 and 17BE when 17B6 is present.
5. **U+200C after a coeng ends the syllable, then disappears.** A base is only re-categorized as a coeng directly after U+17D2, so in `1780 17D2 200C 178A` the ដ starts a new syllable. The invisible-character rule then removes U+200C from the first syllable, leaving `1780 17D2 178A`; normalizing again turns that coeng da into coeng ta: `1780 17D2 178F`. khmer-rs's `normalize` idempotence property leaves out U+200C after U+17D2. `fold` and `skeleton` normalize until nothing changes, so they are stable on all five of these inputs.
6. **`khtest` accepts some combining marks with no base.** Its last alternative `[^ក-្]` matches any single char from U+17D3 to U+17DD, so a lone `17D3` or `17DD` (which render on a dotted circle) and a leading U+200C pass. `check("\u{17D3}")` therefore reports nothing, like the reference. khmer-rs could report them as its own extension, as it does for deprecated characters, without changing the reference-compatible `mark()` output.
