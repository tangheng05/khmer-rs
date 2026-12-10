# Changelog

## 0.1.0 (unreleased)

Rules version 1.

- `normalize`: a port of `khnormal`, the UTN #61 reference by SIL Global, with a list of changed syllables, their byte ranges and reasons. Modern Khmer (`km`) and Middle Khmer (`xhm`).
- `check`: a port of `khtest`; also reports deprecated characters.
- `fold`: search keys without invisible or deprecated characters, optionally with ASCII digits.
- `skeleton` and `confusable`: lookalike detection from UTN #61's confusable tables.
- `khmer` CLI: `normalize`, `check`, `fold`, `skeleton`.
- No disagreements with the reference on 200,000 lines of Khmer Wikipedia and 200,000 random strings.

Speed on 10,000 lines of Khmer Wikipedia (Apple M-series laptop, release build): `normalize` 15 MiB/s, `check` 11 MiB/s, `fold` 4 MiB/s.
