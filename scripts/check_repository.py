#!/usr/bin/env python3
"""Run the current repository checks without models, network access or secrets."""

from __future__ import annotations

import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import publish_mvp_backlog as backlog

ROOT = Path(__file__).resolve().parents[1]


def check_documents():
    names = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=ROOT, check=True, capture_output=True).stdout.decode().split("\0")
    for name in names:
        if not name.endswith(".md"):
            continue
        path = ROOT / name
        if not path.is_file():
            continue  # Git can still list a tracked file deleted in this revision.
        text = path.read_text(encoding="utf-8")
        if text.count("```") % 2:
            raise ValueError(f"Unbalanced code fences: {name}")
        if not text.endswith("\n") or any(line.rstrip() != line for line in text.splitlines()):
            raise ValueError(f"Whitespace/final newline: {name}")
        for target in re.findall(r"\]\(([^)]+)\)", text):
            if "://" in target or target.startswith("mailto:"):
                continue
            relative, _, fragment = target.partition("#")
            destination = path.parent / relative if relative else path
            if not destination.is_file():
                raise ValueError(f"Broken relative link in {name}: {target}")
            if fragment:
                headings = re.findall(r"^#{1,6} (.+)$", destination.read_text(encoding="utf-8"), re.M)
                anchors = [re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-") for h in headings]
                if fragment not in anchors:
                    raise ValueError(f"Broken anchor in {name}: {target}")
    print("Markdown formatting, code fences, local links and anchors passed", flush=True)


def check_generated_backlog():
    manifest = json.loads(backlog.MANIFEST.read_text(encoding="utf-8"))
    backlog.validate(manifest)
    previous = backlog.ROOT
    try:
        with tempfile.TemporaryDirectory() as directory:
            generated_root = Path(directory)
            backlog.ROOT = generated_root
            backlog.render(manifest)
            for generated in generated_root.rglob("*.md"):
                original = ROOT / generated.relative_to(generated_root)
                if not original.is_file() or original.read_text(encoding="utf-8") != generated.read_text(encoding="utf-8"):
                    raise ValueError(f"Outdated generated document: {original.relative_to(ROOT)}")
    finally:
        backlog.ROOT = previous
    print("Ticket manifest, dependencies and generated documents passed", flush=True)


def main():
    check_documents()
    check_generated_backlog()
    subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "tests/automation", "-v"],
                   cwd=ROOT, check=True)
    if not (ROOT / "Cargo.toml").exists():
        print("No Rust workspace exists yet; current checks cover documentation and automation.", flush=True)


if __name__ == "__main__":
    main()
