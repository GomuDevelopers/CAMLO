//! The `camlo` binary, which assembles the harness, adapters and frontends.

use std::process::ExitCode;

const HELP: &str = "\
CAMLO: local AI agents for software development

Usage: camlo [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version

This development build does not implement any agent command yet.";

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    let option = first.as_deref().and_then(|arg| arg.to_str());

    match (option, args.next()) {
        (Some("-h" | "--help"), None) => println!("{HELP}"),
        (Some("-V" | "--version"), None) => println!("camlo {}", env!("CARGO_PKG_VERSION")),
        _ => {
            eprintln!("error: this build of camlo only supports --help and --version");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
