//! Spec for tentpole #1, "Rust for Python Developers".
//! Each Rust binary in src/bin/ must print exactly what its Python twin in python/ prints.
//! Run with `cargo test -p rust-for-python` (needs `python3` on PATH).

use std::process::Command;

fn python(name: &str) -> String {
    let script = format!("{}/python/{name}.py", env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .arg(script)
        .output()
        .expect("python3 not found");
    assert!(out.status.success(), "python/{name}.py failed");
    String::from_utf8(out.stdout).unwrap()
}

fn rust(bin: &str) -> String {
    let out = Command::new(bin).output().unwrap();
    assert!(out.status.success(), "{bin} failed");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn parity_types() {
    assert_eq!(rust(env!("CARGO_BIN_EXE_types")), python("types"));
}

#[test]
fn parity_errors() {
    assert_eq!(rust(env!("CARGO_BIN_EXE_errors")), python("errors"));
}

#[test]
fn parity_ownership() {
    assert_eq!(rust(env!("CARGO_BIN_EXE_ownership")), python("ownership"));
}

#[test]
fn parity_iterators() {
    assert_eq!(rust(env!("CARGO_BIN_EXE_iterators")), python("iterators"));
}

#[test]
fn parity_structs() {
    assert_eq!(rust(env!("CARGO_BIN_EXE_structs")), python("structs"));
}
