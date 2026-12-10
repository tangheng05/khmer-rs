use assert_cmd::Command;
use predicates::prelude::*;

fn khmer() -> Command {
    Command::cargo_bin("khmer").unwrap()
}

#[test]
fn normalize_stdin() {
    khmer()
        .arg("normalize")
        .write_stdin("ខែ្មរ\n")
        .assert()
        .success()
        .stdout("ខ្មែរ\n");
}

#[test]
fn check_reports_missing_base() {
    khmer()
        .arg("check")
        .write_stdin("ា\n")
        .assert()
        .code(1)
        .stdout("-:1:1: missing base\n");
}

#[test]
fn check_valid_is_quiet() {
    khmer()
        .arg("check")
        .write_stdin("ខ្មែរ\n")
        .assert()
        .success()
        .stdout("");
}

#[test]
fn check_column_counts_chars() {
    khmer()
        .arg("check")
        .write_stdin("ok\nខ ា\n")
        .assert()
        .code(1)
        .stdout("-:2:3: missing base\n");
}

#[test]
fn version_has_rules() {
    khmer()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("rules 1"));
}

#[test]
fn fold_ascii_digits() {
    khmer()
        .args(["fold", "--ascii-digits"])
        .write_stdin("ស្ដី ១២\n")
        .assert()
        .success()
        .stdout("ស្តី 12\n");
}

#[test]
fn skeleton_merges_lookalikes() {
    khmer()
        .arg("skeleton")
        .write_stdin("ឪ\nឱ\n")
        .assert()
        .success()
        .stdout("ឱ\nឱ\n");
}

#[test]
fn reads_files() {
    let dir = std::env::temp_dir().join(format!("khmer-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.txt");
    std::fs::write(&file, "ា\n").unwrap();
    khmer()
        .arg("check")
        .arg(&file)
        .assert()
        .code(1)
        .stdout(format!("{}:1:1: missing base\n", file.display()));
}

#[test]
fn normalize_json() {
    khmer()
        .args(["normalize", "--json"])
        .write_stdin("ខែ្មរ\n")
        .assert()
        .success()
        .stdout(
            predicate::str::contains(r#""text":"ខ្មែរ""#).and(predicate::str::contains("reordered")),
        );
}
