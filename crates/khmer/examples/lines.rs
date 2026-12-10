//! Reads lines on stdin, applies an operation to each and prints one result line per input line.
//! Used by `tools/oracle/diff.py`. Usage: `lines <normalize|check> [--lang km|xhm]`.

use std::io::{self, BufRead, BufWriter, Write};

use khmer::{check, mark, normalize_with, Lang};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let op = args.first().map(String::as_str).unwrap_or("normalize");
    let lang = match args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
    {
        Some(l) if l == "xhm" => Lang::Xhm,
        _ => Lang::Km,
    };
    let stdin = io::stdin().lock();
    let mut out = BufWriter::new(io::stdout().lock());
    for line in stdin.split(b'\n') {
        let line = String::from_utf8(line.unwrap()).expect("input must be UTF-8");
        let result = match op {
            "normalize" => normalize_with(&line, lang).text,
            "check" => mark(&line, &check(&line, lang)).unwrap_or_else(|| "ok".into()),
            _ => panic!("unknown op {op}"),
        };
        writeln!(out, "{result}").unwrap();
    }
}
