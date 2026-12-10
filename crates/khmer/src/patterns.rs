//! The reference's `khres` regex fragments, with verbose whitespace and comments removed.
//!
//! Copyright (c) 2021-2024, SIL Global. Licensed under the MIT license:
//! https://opensource.org/licenses/MIT. Ported to Rust for khmer-rs.

use std::sync::LazyLock;

use fancy_regex::Regex;

macro_rules! b {
    () => {
        "[\u{1780}-\u{17A2}\u{17A5}-\u{17B3}\u{25CC}]"
    };
}
macro_rules! non_ro {
    () => {
        "[\u{1780}-\u{1799}\u{179B}-\u{17A2}\u{17A5}-\u{17B3}]"
    };
}
macro_rules! non_ba {
    () => {
        "[\u{1780}-\u{1793}\u{1795}-\u{17A2}\u{17A5}-\u{17B3}]"
    };
}
macro_rules! s1 {
    () => {
        "[\u{1780}-\u{1783}\u{1785}-\u{1788}\u{178A}-\u{178D}\u{178F}-\u{1792}\u{1795}-\u{1797}\u{179E}-\u{17A0}\u{17A2}]"
    };
}
// As in the reference, S2 also contains U+1780 (see docs/research.md, "Upstream questions").
macro_rules! s2 {
    () => {
        "[\u{1784}\u{1780}\u{178E}\u{1793}\u{1794}\u{1798}-\u{179D}\u{17A1}\u{17A3}-\u{17B3}]"
    };
}
macro_rules! va {
    () => {
        "(?:[\u{17B7}-\u{17BA}\u{17BE}\u{17BF}\u{17DD}]|\u{17B6}\u{17C6})"
    };
}
macro_rules! coeng {
    () => {
        concat!("(?:(?:\u{17D2}", non_ro!(), ")?\u{17D2}", b!(), ")")
    };
}
macro_rules! strong {
    () => {
        concat!(
            s1!(),
            "\u{17CC}?(?:\u{17D2}",
            non_ba!(),
            "(?:\u{17D2}",
            non_ba!(),
            ")?)?",
            "|",
            non_ba!(),
            "\u{17CC}?(?:\u{17D2}",
            s1!(),
            "(?:\u{17D2}",
            non_ba!(),
            ")?",
            "|\u{17D2}",
            non_ba!(),
            "\u{17D2}",
            s1!(),
            ")"
        )
    };
}
macro_rules! nstrong {
    () => {
        concat!(
            "(?:",
            s2!(),
            "\u{17CC}?(?:\u{17D2}",
            s2!(),
            "(?:\u{17D2}",
            s2!(),
            ")?)?",
            "|\u{1794}\u{17CC}?(?:",
            coeng!(),
            "(?:",
            coeng!(),
            ")?)?",
            "|",
            b!(),
            "\u{17CC}?(?:\u{17D2}",
            non_ro!(),
            "\u{17D2}\u{1794}",
            "|\u{17D2}\u{1794}(?:\u{17D2}",
            b!(),
            ")))"
        )
    };
}

macro_rules! vax {
    () => {
        concat!("(?:[\u{17C1}-\u{17C5}]?", va!(), ")")
    };
}
macro_rules! vas {
    () => {
        concat!("(?:", va!(), "|[\u{17C1}-\u{17C3}]?\u{17D0})")
    };
}
macro_rules! vasx {
    () => {
        concat!("(?:", vax!(), "|[\u{17C1}-\u{17C3}]?\u{17D0})")
    };
}
macro_rules! shift {
    () => {
        concat!(
            "(?:(?<=",
            strong!(),
            ")\u{17CA}\u{200C}(?=",
            va!(),
            ")",
            "|(?<=",
            nstrong!(),
            ")\u{17C9}\u{200C}(?=",
            vas!(),
            ")",
            "|[\u{17C9}\u{17CA}])"
        )
    };
}
macro_rules! shiftx {
    () => {
        concat!(
            "(?:(?<=",
            strong!(),
            ")\u{17CA}\u{200C}(?=",
            vax!(),
            ")",
            "|(?<=",
            nstrong!(),
            ")\u{17C9}\u{200C}(?=",
            vasx!(),
            ")",
            "|[\u{17C9}\u{17CA}])"
        )
    };
}
macro_rules! v {
    () => {
        "[\u{17B6}-\u{17C5}]?"
    };
}
macro_rules! vx {
    () => {
        concat!(
            "(?:\u{17C1}[\u{17BC}\u{17BD}]?[\u{17B7}\u{17B9}\u{17BA}]?",
            "|[\u{17C2}\u{17C3}]?[\u{17BC}\u{17BD}]?[\u{17B7}-\u{17BA}]\u{17B6}",
            "|[\u{17C2}\u{17C3}]?[\u{17BB}-\u{17BD}]?\u{17B6}",
            "|\u{17BE}[\u{17BC}\u{17BD}]?\u{17B6}?",
            "|[\u{17C1}-\u{17C5}]?\u{17BB}(?![\u{17D0}\u{17DD}])",
            "|[\u{17BF}\u{17C0}]",
            "|[\u{17C2}-\u{17C5}]?[\u{17BC}\u{17BD}]?[\u{17B7}-\u{17BA}]?)"
        )
    };
}
macro_rules! ms {
    () => {
        concat!(
            "(?:(?:[\u{17C6}\u{17CB}\u{17CD}-\u{17CF}\u{17D1}\u{17D3}]",
            "|(?<!\u{17BB})[\u{17D0}\u{17DD}])",
            "[\u{17C6}\u{17CB}\u{17CD}-\u{17D1}\u{17D3}\u{17DD}]?)"
        )
    };
}
macro_rules! msx {
    () => {
        concat!(
            "(?:(?:[\u{17C6}\u{17CB}\u{17CD}-\u{17CF}\u{17D1}\u{17D3}]",
            "|(?<!\u{17BB}[\u{17B6}\u{17C4}\u{17C5}]?)[\u{17D0}\u{17DD}])",
            "[\u{17C6}\u{17CB}\u{17CD}-\u{17D1}\u{17D3}\u{17DD}]?)"
        )
    };
}
macro_rules! fcoeng {
    () => {
        concat!("(?:\u{200D}(?:\u{17D2}", non_ro!(), ")+)")
    };
}
macro_rules! other_syllable {
    () => {
        "|[\u{17A3}\u{17A4}\u{17B4}\u{17B5}]|[^\u{1780}-\u{17D2}])"
    };
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

pub(crate) static INVISIBLES: LazyLock<Regex> =
    LazyLock::new(|| compile("(\u{200D}?\u{17D2})[\u{17D2}\u{200C}\u{200D}]+"));
pub(crate) static EI_AA: LazyLock<Regex> = LazyLock::new(|| compile("\u{17BE}\u{17B6}"));
pub(crate) static E_II: LazyLock<Regex> =
    LazyLock::new(|| compile("\u{17C1}([\u{17BB}-\u{17BD}]?)\u{17B8}"));
pub(crate) static E_AA: LazyLock<Regex> =
    LazyLock::new(|| compile("\u{17C1}([\u{17BB}-\u{17BD}]?)\u{17B6}"));
pub(crate) static OE_U: LazyLock<Regex> = LazyLock::new(|| compile("(\u{17BE})(\u{17BB})"));
pub(crate) static STRONG_U: LazyLock<Regex> = LazyLock::new(|| {
    compile(concat!(
        "((?:",
        strong!(),
        ")[\u{17C1}-\u{17C5}]?)\u{17BB}(?=",
        va!(),
        "|\u{17D0})"
    ))
});
pub(crate) static NSTRONG_U: LazyLock<Regex> = LazyLock::new(|| {
    compile(concat!(
        "((?:",
        nstrong!(),
        ")[\u{17C1}-\u{17C5}]?)\u{17BB}(?=",
        va!(),
        "|\u{17D0})"
    ))
});
pub(crate) static COENG_RO: LazyLock<Regex> =
    LazyLock::new(|| compile("(\u{17D2}\u{179A})(\u{17D2}[\u{1780}-\u{17B3}])"));
pub(crate) static COENG_DA: LazyLock<Regex> = LazyLock::new(|| compile("(\u{17D2})\u{178A}"));

/// The reference's `testsyl`, anchored: one syllable, a deprecated char, or a non-Khmer char.
pub(crate) static TESTSYL: LazyLock<Regex> = LazyLock::new(|| {
    compile(concat!(
        "^(",
        b!(),
        "\u{17CC}?",
        coeng!(),
        "?",
        shift!(),
        "?",
        v!(),
        ms!(),
        "?[\u{17C7}\u{17C8}]?",
        other_syllable!()
    ))
});
/// The reference's `testsylx` (Middle Khmer), anchored.
pub(crate) static TESTSYLX: LazyLock<Regex> = LazyLock::new(|| {
    compile(concat!(
        "^(",
        b!(),
        "\u{17CC}?",
        coeng!(),
        "?",
        shiftx!(),
        "?",
        vx!(),
        msx!(),
        "?[\u{17C7}\u{17C8}]?",
        fcoeng!(),
        "?",
        other_syllable!()
    ))
});
