use std::path::Path;

use khmer::{normalize_with, Lang};
use serde_json::Value;

fn hex(s: &str) -> String {
    s.chars()
        .map(|c| format!("{:04X}", c as u32))
        .collect::<Vec<_>>()
        .join(" ")
}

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
