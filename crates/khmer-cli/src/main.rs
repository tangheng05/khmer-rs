//! `khmer`: normalize, check, fold and skeleton Khmer text, line by line.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use khmer::{Lang, ProblemKind, Reason};
use serde_json::json;

#[derive(Parser)]
#[command(name = "khmer", about = "Khmer text tools (UTN #61)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Put Khmer text in the standard order without changing how it looks
    Normalize(Options),
    /// Report text that breaks the Khmer encoding structure; exits 1 if any
    Check(Options),
    /// Build a search key: normalized, without invisible or deprecated characters
    Fold(Options),
    /// Build a key that lookalike texts share
    Skeleton(Options),
}

#[derive(clap::Args)]
struct Options {
    /// Files to read; stdin when none
    files: Vec<PathBuf>,
    #[arg(long, value_enum, default_value = "km")]
    lang: LangArg,
    /// Map Khmer digits to ASCII (fold)
    #[arg(long)]
    ascii_digits: bool,
    /// Print one JSON object per input line
    #[arg(long)]
    json: bool,
}

#[derive(ValueEnum, Clone, Copy, PartialEq, Eq)]
enum LangArg {
    Km,
    Xhm,
}

fn main() -> ExitCode {
    let version = format!(
        "{} (rules {})",
        env!("CARGO_PKG_VERSION"),
        khmer::RULES_VERSION
    );
    let matches = Cli::command().version(version).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    match run(&cli.command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("khmer: {e}");
            ExitCode::from(2)
        }
    }
}

/// Returns Ok(false) when `check` found a problem.
fn run(command: &Command) -> io::Result<bool> {
    let (Command::Normalize(o) | Command::Check(o) | Command::Fold(o) | Command::Skeleton(o)) =
        command;
    let files = &o.files;
    let mut out = BufWriter::new(io::stdout().lock());
    let mut clean = true;
    if files.is_empty() {
        clean &= process(command, "-", io::stdin().lock(), &mut out)?;
    }
    for path in files {
        let file = File::open(path)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        clean &= process(
            command,
            &path.display().to_string(),
            BufReader::new(file),
            &mut out,
        )?;
    }
    out.flush()?;
    Ok(clean)
}

fn process(
    command: &Command,
    name: &str,
    input: impl BufRead,
    out: &mut impl Write,
) -> io::Result<bool> {
    let (Command::Normalize(o) | Command::Check(o) | Command::Fold(o) | Command::Skeleton(o)) =
        command;
    let lang = match o.lang {
        LangArg::Km => Lang::Km,
        LangArg::Xhm => Lang::Xhm,
    };
    let mut clean = true;
    for (i, line) in input.split(b'\n').enumerate() {
        let line = String::from_utf8(line?).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{name}:{}: not UTF-8", i + 1),
            )
        })?;
        match command {
            Command::Normalize(_) => {
                let n = khmer::normalize_with(&line, lang);
                if o.json {
                    let changes: Vec<_> = n
                        .changes
                        .iter()
                        .map(|c| {
                            json!({
                                "start": c.range.start,
                                "end": c.range.end,
                                "before": c.before,
                                "after": c.after,
                                "reasons": c.reasons.iter().map(|r| reason(*r)).collect::<Vec<_>>(),
                            })
                        })
                        .collect();
                    writeln!(out, "{}", json!({ "text": n.text, "changes": changes }))?;
                } else {
                    writeln!(out, "{}", n.text)?;
                }
            }
            Command::Check(_) => {
                let problems = khmer::check(&line, lang);
                clean &= problems.is_empty();
                if o.json {
                    let list: Vec<_> = problems
                        .iter()
                        .map(|p| json!({ "start": p.range.start, "end": p.range.end, "kind": kind(p.kind, &line[p.range.clone()]) }))
                        .collect();
                    writeln!(out, "{}", json!({ "line": i + 1, "problems": list }))?;
                } else {
                    for p in &problems {
                        let col = line[..p.range.start].chars().count() + 1;
                        writeln!(
                            out,
                            "{name}:{}:{col}: {}",
                            i + 1,
                            kind(p.kind, &line[p.range.clone()])
                        )?;
                    }
                }
            }
            Command::Fold(_) | Command::Skeleton(_) => {
                let text = match command {
                    Command::Fold(_) => khmer::fold(
                        &line,
                        khmer::FoldOptions {
                            ascii_digits: o.ascii_digits,
                        },
                    ),
                    _ => khmer::skeleton(&line),
                };
                if o.json {
                    writeln!(out, "{}", json!({ "text": text }))?;
                } else {
                    writeln!(out, "{text}")?;
                }
            }
        }
    }
    Ok(clean)
}

fn kind(kind: ProblemKind, text: &str) -> String {
    let codes = || {
        text.chars()
            .map(|c| format!("U+{:04X}", c as u32))
            .collect::<Vec<_>>()
            .join(" ")
    };
    match kind {
        ProblemKind::MissingBase => "missing base".into(),
        ProblemKind::Invalid => format!("invalid {}", codes()),
        ProblemKind::Deprecated(c) => format!("deprecated U+{:04X}", c as u32),
        _ => "problem".into(),
    }
}

fn reason(reason: Reason) -> &'static str {
    match reason {
        Reason::Reordered => "reordered",
        Reason::InvisibleRemoved => "invisible-removed",
        Reason::VowelSequence => "vowel-sequence",
        Reason::ShifterFromU => "shifter-from-u",
        Reason::CoengRoOrder => "coeng-ro-order",
        Reason::CoengDaToTa => "coeng-da-to-ta",
        Reason::FinalCoengMarked => "final-coeng-marked",
        _ => "other",
    }
}
