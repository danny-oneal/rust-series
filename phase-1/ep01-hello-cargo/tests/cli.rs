//! Acceptance spec for Ep 1: `greet`. Make every test pass with `cargo test -p greet`.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_greet"))
        .args(args)
        .output()
        .unwrap()
}

fn assert_greets(args: &[&str], expected: &str) {
    let out = run(args);
    assert_eq!(out.status.code(), Some(0), "args: {args:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        expected,
        "args: {args:?}"
    );
}

#[test]
fn no_args_greets_world() {
    assert_greets(&[], "Hello, world!\n");
}

#[test]
fn one_name() {
    assert_greets(&["Ada"], "Hello, Ada!\n");
}

#[test]
fn two_names_joined_with_and() {
    assert_greets(&["Ada", "Grace"], "Hello, Ada and Grace!\n");
}

#[test]
fn three_names_use_oxford_comma() {
    assert_greets(
        &["Ada", "Grace", "Linus"],
        "Hello, Ada, Grace, and Linus!\n",
    );
}

#[test]
fn shout_uppercases() {
    assert_greets(&["--shout", "Ada"], "HELLO, ADA!\n");
}

#[test]
fn shout_anywhere() {
    assert_greets(&["Ada", "--shout"], "HELLO, ADA!\n");
}

#[test]
fn unicode_names() {
    assert_greets(&["Zoë"], "Hello, Zoë!\n");
    assert_greets(&["--shout", "Zoë"], "HELLO, ZOË!\n");
}

#[test]
fn unknown_option_fails() {
    let out = run(&["--loud"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "error: unknown option '--loud'\n"
    );
}
