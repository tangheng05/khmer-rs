# khmer-rs

Khmer text tools in Rust that run everywhere: put Khmer text in one standard order, check it for invalid or lookalike sequences, convert old Limon and ABC documents to Unicode (keeping their formatting), say numbers as Khmer words and back, and split words. As a library, a CLI, in the browser, in Python and through a Telegram bot.

> **Status:** planning. Nothing is published yet. See the [roadmap](ROADMAP.md).

## What it is for

- **Search that works.** The same Khmer word can be typed in different orders that look identical; khmer-rs puts it in one standard order.
- **Old documents.** Files typed in Limon or ABC fonts become real Unicode Khmer, including `.docx` with its formatting kept.
- **Speech.** Text-to-speech needs "15,000៛" as words; speech-to-text needs it back as digits.
- **Words.** Khmer has no spaces between words; khmer-rs finds them.

For everyone else there will be a website that does all of this in your browser (your text and files never leave your device) and a Telegram bot.

## Documents

- [Design](docs/design.md): why, goals, architecture and tech stack
- [Roadmap](ROADMAP.md): milestones
- [Research](docs/research.md): what we learned, with sources
- [Prior art](docs/prior-art.md): the tools this builds on and checks against, and their licenses

## Credits

Normalization follows Unicode Technical Note #61 and ports its MIT reference implementation by SIL Global. Numbers are checked against [Tha](https://pypi.org/project/tha/).

## License

[MIT](LICENSE)
