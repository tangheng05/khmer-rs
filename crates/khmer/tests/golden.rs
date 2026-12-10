use std::path::Path;

use khmer::{fold, normalize_with, skeleton, FoldOptions, Lang};
use serde_json::Value;

fn hex(s: &str) -> String {
    s.chars()
        .map(|c| format!("{:04X}", c as u32))
        .collect::<Vec<_>>()
        .join(" ")
}

const OPS: [&str; 4] = ["normalize", "check", "fold", "skeleton"];

fn cases(op: &str) -> Vec<Value> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                if line.trim().is_empty() {
                    continue;
                }
                let case: Value = serde_json::from_str(line).unwrap();
                if case["op"] == op {
                    out.push(case);
                }
            }
        }
    }
    out
}

fn lang(case: &Value) -> Lang {
    match case["lang"].as_str() {
        Some("xhm") => Lang::Xhm,
        _ => Lang::Km,
    }
}

#[test]
fn normalize_golden() {
    let cases = cases("normalize");
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for case in &cases {
        let input = case["input"].as_str().unwrap();
        let expected = case["expected"].as_str().unwrap();
        let got = normalize_with(input, lang(case)).text;
        if got != expected {
            failures.push(format!(
                "[{}] {}\n  expected {}\n  got      {}",
                case["source"].as_str().unwrap_or("?"),
                hex(input),
                hex(expected),
                hex(&got)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn check_golden() {
    let cases = cases("check");
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for case in &cases {
        let input = case["input"].as_str().unwrap();
        let expected = case["expected"].as_str();
        let got = khmer::mark(input, &khmer::check(input, lang(case)));
        if got.as_deref() != expected {
            failures.push(format!(
                "[{}] {}\n  expected {:?}\n  got      {:?}",
                case["source"].as_str().unwrap_or("?"),
                hex(input),
                expected,
                got
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn every_op_is_known() {
    let known: usize = OPS.iter().map(|op| cases(op).len()).sum();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden");
    let mut all = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            all += std::fs::read_to_string(&path)
                .unwrap()
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count();
        }
    }
    assert_eq!(known, all, "some golden lines have an op no test runs");
}

fn text_golden(op: &str, run: impl Fn(&str, &Value) -> String) {
    let cases = cases(op);
    assert!(!cases.is_empty(), "no {op} cases");
    let mut failures = Vec::new();
    for case in &cases {
        let input = case["input"].as_str().unwrap();
        let expected = case["expected"].as_str().unwrap();
        let got = run(input, case);
        if got != expected {
            failures.push(format!(
                "[{}] {}\n  expected {}\n  got      {}",
                case["note"].as_str().unwrap_or("?"),
                hex(input),
                hex(expected),
                hex(&got)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn fold_golden() {
    text_golden("fold", |input, case| {
        fold(
            input,
            FoldOptions {
                ascii_digits: case["ascii_digits"].as_bool().unwrap_or(false),
            },
        )
    });
}

#[test]
fn skeleton_golden() {
    text_golden("skeleton", |input, _| skeleton(input));
}
