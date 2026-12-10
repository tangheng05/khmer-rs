//! `khmer`: normalize, check, fold and skeleton Khmer text, line by line.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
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
    Normalize {
        #[command(flatten)]
        lang: LangOpt,
        #[command(flatten)]
        input: Input,
    },
    /// Report text that breaks the Khmer encoding structure; exits 1 if any
    Check {
        #[command(flatten)]
        lang: LangOpt,
        #[command(flatten)]
        input: Input,
    },
    /// Build a search key: normalized, without invisible or deprecated characters
    Fold {
        /// Map Khmer digits to ASCII
        #[arg(long)]
        ascii_digits: bool,
        #[command(flatten)]
        input: Input,
    },
    /// Build a key that lookalike texts share
    Skeleton {
        #[command(flatten)]
        input: Input,
    },
}

#[derive(Args)]
struct LangOpt {
    #[arg(long, value_enum, default_value = "km")]
    lang: LangArg,
}

#[derive(Args)]
struct Input {
    /// Files to read; stdin when none or `-`
    files: Vec<PathBuf>,
    /// Print one JSON object per input line
    #[arg(long)]
    json: bool,
}

#[derive(ValueEnum, Clone, Copy)]
enum LangArg {
    Km,
    Xhm,
}

impl LangOpt {
    fn lang(&self) -> Lang {
        match self.lang {
            LangArg::Km => Lang::Km,
            LangArg::Xhm => Lang::Xhm,
        }
    }
}

impl Command {
    fn input(&self) -> &Input {
        match self {
            Command::Normalize { input, .. }
            | Command::Check { input, .. }
            | Command::Fold { input, .. }
            | Command::Skeleton { input } => input,
        }
    }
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
        // The reader stopped early (`| head`); that's not a failure.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("khmer: {e}");
            ExitCode::from(2)
        }
    }
}

/// Returns Ok(false) when `check` found a problem.
fn run(command: &Command) -> io::Result<bool> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut clean = true;
    let files = &command.input().files;
    let stdin = [PathBuf::from("-")];
    for path in if files.is_empty() { &stdin[..] } else { files } {
        if path.as_os_str() == "-" {
            clean &= process(command, "-", io::stdin().lock(), &mut out)?;
        } else {
            let file = File::open(path)
                .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
            let name = path.display().to_string();
            clean &= process(command, &name, BufReader::new(file), &mut out)?;
        }
    }
    out.flush()?;
    Ok(clean)
}

fn process(
    command: &Command,
    name: &str,
    mut input: impl BufRead,
    out: &mut impl Write,
) -> io::Result<bool> {
    let json = command.input().json;
    let mut clean = true;
    let mut buf = Vec::new();
    for number in 1.. {
        buf.clear();
        if input.read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let ending = if buf.ends_with(b"\r\n") {
            "\r\n"
        } else if buf.ends_with(b"\n") {
            "\n"
        } else {
            ""
        };
        buf.truncate(buf.len() - ending.len());
        let line = std::str::from_utf8(&buf).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{name}:{number}: not UTF-8"),
            )
        })?;
        let text = match command {
            Command::Check { lang, .. } => {
                let problems = khmer::check(line, lang.lang());
                clean &= problems.is_empty();
                write_problems(out, name, number, line, &problems, json)?;
                continue;
            }
            Command::Normalize { lang, .. } => {
                let n = khmer::normalize_with(line, lang.lang());
                if json {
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
                    continue;
                }
                n.text
            }
            Command::Fold { ascii_digits, .. } => khmer::fold(
                line,
                khmer::FoldOptions {
                    ascii_digits: *ascii_digits,
                },
            ),
            Command::Skeleton { .. } => khmer::skeleton(line),
        };
        if json {
            writeln!(out, "{}", json!({ "text": text }))?;
        } else {
            write!(out, "{text}{ending}")?;
        }
    }
    Ok(clean)
}

fn write_problems(
    out: &mut impl Write,
    name: &str,
    number: usize,
    line: &str,
    problems: &[khmer::Problem],
    json: bool,
) -> io::Result<()> {
    if json {
        let list: Vec<_> = problems
            .iter()
            .map(|p| json!({ "start": p.range.start, "end": p.range.end, "kind": kind(p.kind, &line[p.range.clone()]) }))
            .collect();
        return writeln!(out, "{}", json!({ "line": number, "problems": list }));
    }
    // Problems come in order, so the column is counted incrementally.
    let (mut pos, mut col) = (0, 1);
    for p in problems {
        col += line[pos..p.range.start].chars().count();
        pos = p.range.start;
        writeln!(
            out,
            "{name}:{number}:{col}: {}",
            kind(p.kind, &line[p.range.clone()])
        )?;
    }
    Ok(())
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
