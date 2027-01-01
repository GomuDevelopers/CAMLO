# Development Guide

The Rust workspace currently contains crate boundaries, the
[message protocol](protocol.md) and a minimal `camlo` binary. No agent command is
implemented yet.

## Toolchain

Install Rust with [rustup](https://rustup.rs). On Windows, also install the
Visual Studio C++ build tools that rustup asks for; on Linux, install a C linker
such as the one provided by GCC.

`rust-toolchain.toml` selects Rust 1.90.0, and rustup downloads it when needed.
The minimum supported Rust version (MSRV) is **1.90**, with Edition 2024. It is
the highest minimum among the current releases of the libraries selected in the
[architecture](architecture.md#2-technology-stack), set by Tree-sitter. Cargo
refuses to build with an older toolchain and reports the required version.

To raise the MSRV, update `rust-version` in `Cargo.toml`, `channel` in
`rust-toolchain.toml` and this section together.

## Build and check

From the repository root:

```bash
cargo build --workspace --locked
cargo run --locked --package camlo-cli -- --help
```

Run every Rust check before opening a pull request (requires Python 3):

```bash
python scripts/check_workspace.py
```

The script stops at the first failure and runs:

```bash
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

`--locked` makes Cargo fail if `Cargo.lock` is out of date. After an intentional
dependency change, run `cargo check --workspace` and commit the updated lockfile.

## Crates and dependency direction

| Crate | Responsibility | Workspace dependencies |
| --- | --- | --- |
| `camlo-protocol` | Versioned messages and tool schemas | None |
| `camlo-core` | Domain types, errors and component interfaces | protocol |
| `camlo-harness` | Deterministic task execution | core, protocol |
| `camlo-inference` | Inference runtime adapters | core, protocol |
| `camlo-policy` | Permission decisions and isolation | core, protocol |
| `camlo-workspace` | Workspace discovery and protected file access | core, protocol |
| `camlo-storage` | Session and index persistence | core, protocol |
| `camlo-context` | Repository search and context selection | core, protocol, workspace |
| `camlo-tools` | File, Git and validation tools | core, policy, protocol, workspace |
| `camlo-tui` | Interactive terminal interface | core, protocol |
| `camlo-cli` | `camlo` binary that assembles the components | All of the above |

These rules keep the harness independent of the terminal and inference engine:

- Interfaces consumed by the harness belong in `camlo-core`. Adapter crates
  implement them, and `camlo-cli` connects the implementations to the harness.
- Ratatui and Crossterm stay in `camlo-tui`. The llama.cpp process and HTTP
  transport stay in `camlo-inference`.
- Declare dependency versions in `[workspace.dependencies]` and inherit them with
  `workspace = true`.

A test in `camlo-harness` inspects `cargo tree` and fails if the harness reaches
a frontend, an adapter crate or a known transport library. To inspect the graph:

```bash
cargo tree --package camlo-harness --edges normal,build --target all
```
