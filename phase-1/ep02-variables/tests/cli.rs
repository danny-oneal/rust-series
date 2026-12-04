//! Acceptance spec for Ep 2: `convert <value> <from> <to>`.
//! Make every test pass with `cargo test -p convert`.
//!
//! Units (lowercase): length m, km, mi (1609.344 m), ft (0.3048 m);
//! mass g, kg, lb (453.59237 g); temperature c, f, k.
//! Numbers print rounded to 3 decimals, trailing zeros and a trailing `.` trimmed,
//! and `-0` prints as `0`.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_convert"))
        .args(args)
        .output()
        .unwrap()
}

fn assert_converts(args: &[&str], expected: &str) {
    let out = run(args);
    assert_eq!(out.status.code(), Some(0), "args: {args:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        expected,
        "args: {args:?}"
    );
}

fn assert_fails(args: &[&str], expected_stderr: &str) {
    let out = run(args);
    assert_eq!(out.status.code(), Some(2), "args: {args:?}");
    assert!(out.stdout.is_empty(), "args: {args:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        expected_stderr,
        "args: {args:?}"
    );
}

#[test]
fn length() {
    assert_converts(&["10", "km", "mi"], "10 km = 6.214 mi\n");
    assert_converts(&["3", "ft", "m"], "3 ft = 0.914 m\n");
}

#[test]
fn temperature() {
    assert_converts(&["100", "c", "f"], "100 c = 212 f\n");
    assert_converts(&["-40", "f", "c"], "-40 f = -40 c\n");
    assert_converts(&["0", "k", "c"], "0 k = -273.15 c\n");
}

#[test]
fn mass() {
    assert_converts(&["1", "lb", "g"], "1 lb = 453.592 g\n");
    assert_converts(&["2.5", "kg", "lb"], "2.5 kg = 5.512 lb\n");
}

#[test]
fn incompatible_units() {
    assert_fails(&["10", "km", "kg"], "error: cannot convert km to kg\n");
}

#[test]
fn unknown_unit() {
    assert_fails(&["10", "parsec", "m"], "error: unknown unit 'parsec'\n");
}

#[test]
fn not_a_number() {
    assert_fails(&["ten", "km", "mi"], "error: 'ten' is not a number\n");
}

#[test]
fn rejects_non_finite_numbers() {
    // Rust's f64 parser accepts "nan" and "inf"; a unit converter shouldn't.
    assert_fails(&["nan", "km", "mi"], "error: 'nan' is not a number\n");
    assert_fails(&["inf", "km", "mi"], "error: 'inf' is not a number\n");
}

#[test]
fn wrong_arg_count() {
    assert_fails(&["10", "km"], "usage: convert <value> <from> <to>\n");
}
