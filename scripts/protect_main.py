#!/usr/bin/env python3
"""Apply and verify the reviewed main protection using an administrator's gh login."""

from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "GomuDevelopers/CAMLO"
OWNER = "rustnew"
POLICY = ROOT / ".github/main-protection.json"
BASE = f"repos/{REPOSITORY}"


class ProtectionError(RuntimeError):
    """Protection was not applied or did not pass verification."""


def api(method, endpoint, payload=None):
    args = ["gh", "api", "--method", method, endpoint]
    if payload is not None:
        args += ["--input", "-"]
    try:
        result = subprocess.run(args, input=None if payload is None else json.dumps(payload),
                                text=True, capture_output=True, timeout=60)
    except FileNotFoundError:
        raise ProtectionError("Install GitHub CLI and sign in with the repository administrator account") from None
    except subprocess.TimeoutExpired:
        raise ProtectionError("GitHub request timed out; run --verify before retrying --apply") from None
    if result.returncode:
        raise ProtectionError(result.stderr.strip() or "GitHub API request failed")
    return json.loads(result.stdout)


def actors(section, field):
    values = section.get(field, [])
    key = "login" if field == "users" else "slug"
    return {v[key] if isinstance(v, dict) else v for v in values}


def verify_policy(actual, desired):
    failures = []
    checks = actual.get("required_status_checks") or {}
    expected = {(c["context"], c["app_id"]) for c in desired["required_status_checks"]["checks"]}
    received = {(c["context"], c.get("app_id")) for c in checks.get("checks", [])}
    if not checks.get("strict") or not expected <= received:
        failures.append("strict Linux/Windows checks from GitHub Actions")
    if not (actual.get("enforce_admins") or {}).get("enabled"):
        failures.append("administrator enforcement")
    review = actual.get("required_pull_request_reviews") or {}
    for flag in ("dismiss_stale_reviews", "require_code_owner_reviews"):
        if review.get(flag) is not True:
            failures.append(flag)
    if review.get("required_approving_review_count") != 1:
        failures.append("exactly one required owner approval")
    for name, section in (("push/merge", actual.get("restrictions") or {}),
                          ("review dismissal", review.get("dismissal_restrictions") or {})):
        if actors(section, "users") != {OWNER} or actors(section, "teams") or actors(section, "apps"):
            failures.append(name + " must be restricted to @" + OWNER)
    bypass = review.get("bypass_pull_request_allowances") or {}
    if any(actors(bypass, field) for field in ("users", "teams", "apps")):
        failures.append("empty PR bypass allowances")
    for name, required in (("required_conversation_resolution", True),
                           ("allow_force_pushes", False), ("allow_deletions", False)):
        value = actual.get(name)
        if not isinstance(value, dict) or value.get("enabled") is not required:
            failures.append(name)
    if failures:
        raise ProtectionError("Protection verification failed: " + ", ".join(failures))


def verify_green_checks(check_runs, policy):
    for expected in policy["required_status_checks"]["checks"]:
        matches = [c for c in check_runs if c["name"] == expected["context"]
                   and c["app"]["id"] == expected["app_id"]]
        latest = max(matches, key=lambda c: c["id"], default=None)
        if latest is None or latest["status"] != "completed" or latest["conclusion"] != "success":
            raise ProtectionError(f"Wait for a successful current-main check: {expected['context']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--print", action="store_true", help="print the reviewed policy without network access")
    mode.add_argument("--apply", action="store_true", help="activate protection and read it back")
    mode.add_argument("--verify", action="store_true", help="read and validate existing protection")
    args = parser.parse_args()
    policy = json.loads(POLICY.read_text(encoding="utf-8"))
    if args.print:
        print(json.dumps(policy, indent=2))
        return
    account = api("GET", "user")["login"]
    if account != OWNER:
        raise ProtectionError(f"Sign in as @{OWNER}; the active account is @{account}")
    if not api("GET", BASE).get("permissions", {}).get("admin"):
        raise ProtectionError("This login needs repository Administration write access")
    branch = api("GET", BASE + "/branches/main")
    codeowners = api("GET", BASE + "/contents/.github/CODEOWNERS?ref=main")
    content = base64.b64decode(codeowners["content"]).decode("utf-8")
    entries = [line.strip() for line in content.splitlines() if line.strip() and not line.startswith("#")]
    if entries != [f"* @{OWNER}"]:
        raise ProtectionError("Publish the reviewed sole-owner CODEOWNERS on main first")
    endpoint = BASE + "/branches/main/protection"
    if args.verify or branch["protected"]:
        actual = api("GET", endpoint)
        verify_policy(actual, policy)
        print(f"Verified: {REPOSITORY}/main is protected; only @{OWNER} can satisfy required owner review")
        return
    checks = api("GET", BASE + f"/commits/{branch['commit']['sha']}/check-runs?per_page=100")
    verify_green_checks(checks["check_runs"], policy)
    # Refuse an unrelated policy change that appeared during validation.
    current = api("GET", BASE + "/branches/main")
    if current["protected"] or current["commit"]["sha"] != branch["commit"]["sha"]:
        raise ProtectionError("Main changed during validation; inspect it and rerun")
    api("PUT", endpoint, policy)
    actual = api("GET", endpoint)
    verify_policy(actual, policy)
    if not api("GET", BASE + "/branches/main")["protected"]:
        raise ProtectionError("GitHub does not report main as protected")
    print(f"Activated and verified: {REPOSITORY}/main; required owner @{OWNER}; Linux and Windows CI required")


if __name__ == "__main__":
    try:
        main()
    except (ProtectionError, ValueError, KeyError) as error:
        print(f"Protection not confirmed: {error}", file=sys.stderr)
        sys.exit(1)
