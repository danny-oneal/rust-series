//! Acceptance spec for Ep 3: `textstats [--top N] [FILE]`.
//! Make every test pass with `cargo test -p textstats`.
//!
//! Reads FILE, or stdin when no FILE is given, and prints:
//!   lines: L        (str::lines().count())
//!   words: W        (whitespace-separated)
//!   chars: C        (chars().count(), so "é" is one char)
//!   top terms:
//!     {term} {count}   for the top N terms (default 5), by count descending, then alphabetically.
//! A term is a word lowercased, with leading and trailing ASCII punctuation trimmed;
//! words that become empty are not terms.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_textstats"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn run_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_textstats"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that exits without reading stdin closes the pipe; that's not this test's concern.
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

fn stdout(out: &Output) -> String {
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout.clone()).unwrap()
}

const CAT_DOG: &str = "the cat\nthe dog\n";
const CAT_DOG_REPORT: &str =
    "lines: 2\nwords: 4\nchars: 16\ntop terms:\n  the 2\n  cat 1\n  dog 1\n";

#[test]
fn counts_stdin() {
    assert_eq!(stdout(&run_stdin(&[], CAT_DOG.as_bytes())), CAT_DOG_REPORT);
}

#[test]
fn top_limits_terms() {
    let report = stdout(&run_stdin(&["--top", "1"], CAT_DOG.as_bytes()));
    assert!(report.ends_with("top terms:\n  the 2\n"), "{report}");
}

#[test]
fn case_and_punctuation() {
    assert_eq!(
        stdout(&run_stdin(&[], b"The end. THE END!")),
        "lines: 1\nwords: 4\nchars: 17\ntop terms:\n  end 2\n  the 2\n"
    );
}

#[test]
fn unicode_chars() {
    // Precomposed (NFC) characters: é is U+00E9 and ï is U+00EF, one char each.
    let report = stdout(&run_stdin(&[], "caf\u{e9} caf\u{e9} na\u{ef}ve".as_bytes()));
    assert!(report.contains("chars: 15\n"), "{report}");
    assert!(
        report.ends_with("top terms:\n  caf\u{e9} 2\n  na\u{ef}ve 1\n"),
        "{report}"
    );
}

#[test]
fn empty_input() {
    assert_eq!(
        stdout(&run_stdin(&[], b"")),
        "lines: 0\nwords: 0\nchars: 0\ntop terms:\n"
    );
}

#[test]
fn reads_file() {
    let path = std::env::temp_dir().join(format!("textstats-{}.txt", std::process::id()));
    std::fs::write(&path, CAT_DOG).unwrap();
    let out = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(stdout(&out), CAT_DOG_REPORT);
}

#[test]
fn missing_file() {
    let out = run(&["nope.txt"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("error: cannot read 'nope.txt'"),
        "{stderr}"
    );
}

#[test]
fn invalid_utf8_is_an_error() {
    let out = run_stdin(&[], &[0xff, 0xfe]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("error: cannot read '<stdin>'"),
        "{stderr}"
    );
}

#[test]
fn bad_top_value() {
    let out = run(&["--top", "x"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "error: --top expects a number\n"
    );
}
