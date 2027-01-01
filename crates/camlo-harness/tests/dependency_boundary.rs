//! Keeps frontends and concrete adapters out of the harness dependency graph.

use std::process::Command;

/// Workspace crates the harness may reach, directly or transitively.
const ALLOWED_WORKSPACE_CRATES: [&str; 3] = ["camlo-core", "camlo-harness", "camlo-protocol"];

/// External crates that belong to the terminal interface or a model transport.
const FORBIDDEN_EXTERNAL_CRATES: [&str; 5] =
    ["ratatui", "ratatui-core", "crossterm", "reqwest", "hyper"];

fn is_forbidden(name: &str) -> bool {
    (name.starts_with("camlo-") && !ALLOWED_WORKSPACE_CRATES.contains(&name))
        || name.starts_with("llama")
        || FORBIDDEN_EXTERNAL_CRATES.contains(&name)
}

#[test]
fn harness_has_no_frontend_or_adapter_dependency() {
    // All targets and features are included so a platform-specific or optional
    // dependency cannot bypass the check.
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--package", "camlo-harness", "--locked"])
        .args(["--edges", "normal,build", "--target", "all"])
        .args(["--all-features", "--prefix", "none", "--format", "{p}"])
        .output()
        .expect("cargo tree should start");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = String::from_utf8(output.stdout).expect("cargo tree should print UTF-8");
    let names: Vec<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(names.contains(&"camlo-harness"), "unexpected tree: {tree}");

    let forbidden: Vec<&str> = names
        .into_iter()
        .filter(|name| is_forbidden(name))
        .collect();
    assert!(
        forbidden.is_empty(),
        "camlo-harness must use camlo-core interfaces instead of {forbidden:?}; \
         see docs/development.md"
    );
}
