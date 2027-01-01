//! Checks the behavior of the `camlo` binary.

use std::process::{Command, Output};

fn camlo(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_camlo"))
        .args(args)
        .output()
        .expect("the camlo binary should start")
}

#[test]
fn prints_version() {
    let output = camlo(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        concat!("camlo ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_states_that_agent_commands_are_missing() {
    let output = camlo(&["--help"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("does not implement any agent"));
}

#[test]
fn rejects_unimplemented_usage() {
    for args in [&[][..], &["doctor"], &["--version", "extra"]] {
        let output = camlo(args);
        assert_eq!(output.status.code(), Some(2), "arguments: {args:?}");
        assert!(output.stdout.is_empty(), "arguments: {args:?}");
        assert!(!output.stderr.is_empty(), "arguments: {args:?}");
    }
}
