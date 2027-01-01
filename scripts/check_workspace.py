#!/usr/bin/env python3
"""Build and check the Rust workspace with the same commands as CI."""

from __future__ import annotations

from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]

COMMANDS = (
    ("cargo", "fmt", "--all", "--", "--check"),
    ("cargo", "check", "--workspace", "--locked"),
    ("cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"),
    ("cargo", "test", "--workspace", "--locked"),
)


def main():
    if shutil.which("cargo") is None:
        print("error: cargo was not found. Install Rust from https://rustup.rs, "
              "then open a new terminal.", file=sys.stderr)
        return 1
    for command in COMMANDS:
        print("+ " + " ".join(command), flush=True)
        status = subprocess.run(command, cwd=ROOT).returncode
        if status:
            print(f"error: command failed: {' '.join(command)}", file=sys.stderr)
            return status
    print("Rust workspace checks passed", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
