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

#[test]
fn dash_reads_stdin() {
    khmer()
        .args(["normalize", "-"])
        .write_stdin("ខែ្មរ\n")
        .assert()
        .success()
        .stdout("ខ្មែរ\n");
}

#[test]
fn keeps_line_endings() {
    khmer()
        .arg("normalize")
        .write_stdin("ខែ្មរ\r\nabc")
        .assert()
        .success()
        .stdout("ខ្មែរ\r\nabc");
}

#[test]
fn rejects_flags_that_do_not_apply() {
    khmer()
        .args(["fold", "--lang", "xhm"])
        .write_stdin("")
        .assert()
        .code(2);
    khmer()
        .args(["normalize", "--ascii-digits"])
        .write_stdin("")
        .assert()
        .code(2);
    khmer()
        .args(["skeleton", "--lang", "km"])
        .write_stdin("")
        .assert()
        .code(2);
}

#[test]
fn closed_pipe_is_not_an_error() {
    use std::io::Read;
    use std::process::{Command as Std, Stdio};
    let mut child = Std::new(assert_cmd::cargo::cargo_bin("khmer"))
        .arg("normalize")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let input = "ក\n".repeat(200_000);
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        let _ = stdin.write_all(input.as_bytes());
    });
    let status = child.wait().unwrap();
    writer.join().unwrap();
    let mut err = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut err)
        .unwrap();
    assert!(status.success(), "status {status:?}, stderr {err:?}");
    assert_eq!(err, "");
}

#[test]
fn many_problems_on_one_line_are_fast() {
    let input = format!("{}\n", "\u{17D2}".repeat(300_000));
    let t = std::time::Instant::now();
    khmer().arg("check").write_stdin(input).assert().code(1);
    assert!(t.elapsed().as_secs_f32() < 3.0);
}
