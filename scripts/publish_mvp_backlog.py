#!/usr/bin/env python3
"""Render, publish and verify the managed CAMLO MVP backlog using GitHub APIs."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import sys
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs/specifications/mvp-v0.1.0-tickets.json"
PHASES = {1: "Foundation", 2: "Inference", 3: "Harness", 4: "Code Agent",
          5: "Terminal UI", 6: "Evaluation", 7: "Release"}
PRIORITIES = {
    "P0": ("Blocking foundation or safety gate", "b60205"),
    "P1": ("Essential MVP capability", "d93f0b"),
    "P2": ("Required release polish after the core path", "0e8a16"),
}


class PublishError(RuntimeError):
    """An actionable API, integrity or manifest error."""


class GitHub:
    def __init__(self, token: str):
        self.token = token

    def request(self, method: str, path: str, payload=None):
        url = "https://api.github.com" + path
        data = None if payload is None else json.dumps(payload).encode()
        headers = {"Accept": "application/vnd.github+json",
                   "Authorization": f"Bearer {self.token}",
                   "X-GitHub-Api-Version": "2022-11-28",
                   "Content-Type": "application/json",
                   "User-Agent": "CAMLO-MVP-backlog-publisher"}
        try:
            with urlopen(Request(url, data=data, headers=headers, method=method),
                         timeout=30) as response:
                return json.load(response)
        except HTTPError as exc:
            # Report the API message, never headers, credentials or full payloads.
            try:
                message = json.loads(exc.read()).get("message", "API request failed")
            except (ValueError, AttributeError):
                message = "API request failed"
            raise PublishError(f"GitHub HTTP {exc.code}: {message}") from None
        except (URLError, TimeoutError) as exc:
            raise PublishError(f"GitHub connection failed: {type(exc).__name__}; rerun safely") from None

    def pages(self, path: str):
        result = []
        separator = "&" if "?" in path else "?"
        page = 1
        while True:
            items = self.request("GET", f"{path}{separator}per_page=100&page={page}")
            if not isinstance(items, list):
                raise PublishError("Unexpected paginated GitHub response")
            result.extend(items)
            if len(items) < 100:
                return result
            page += 1

    def graphql(self, query: str, variables: dict):
        response = self.request("POST", "/graphql", {"query": query, "variables": variables})
        if response.get("errors"):
            messages = "; ".join(e.get("message", "GraphQL error") for e in response["errors"])
            raise PublishError(messages)
        return response["data"]


def validate(manifest: dict):
    tickets = manifest["tickets"]
    if len(tickets) != 40 or {t["id"] for t in tickets} != set(range(1, 41)):
        raise PublishError("Expected exactly MVP-01 through MVP-40")
    by_id = {t["id"]: t for t in tickets}
    for ticket in tickets:
        if ticket["priority"] not in PRIORITIES or ticket["phase"] not in PHASES:
            raise PublishError("Invalid priority or phase")
        for field in ("title", "why", "objective", "deliverable", "requirements", "acceptance", "tests"):
            if not ticket.get(field):
                raise PublishError(f"MVP-{ticket['id']:02}: missing {field}")
        if len(ticket["tests"]) < 3 or len(ticket["acceptance"]) < 3:
            raise PublishError("Each ticket needs explicit acceptance and test coverage")
        if any(dep not in by_id or dep == ticket["id"] for dep in ticket["deps"]):
            raise PublishError("Invalid dependency")
    visiting, visited = set(), set()

    def visit(number):
        if number in visiting:
            raise PublishError("Cyclic ticket dependencies")
        if number in visited:
            return
        visiting.add(number)
        for dep in by_id[number]["deps"]:
            visit(dep)
        visiting.remove(number)
        visited.add(number)

    for number in by_id:
        visit(number)


def marker(key: str, end=False):
    return f"<!-- {'/' if end else ''}camlo-mvp:0.1.0:{key} -->"


def managed(key: str, text: str):
    return marker(key) + "\n" + text.rstrip() + "\n" + marker(key, True) + "\n"


def replace_managed(existing: str, key: str, new: str):
    start, end = marker(key), marker(key, True)
    if existing.count(start) != 1 or existing.count(end) != 1:
        raise PublishError(f"Missing/duplicate managed region for {key}; refusing to overwrite")
    before, rest = existing.split(start, 1)
    previous, after = rest.split(end, 1)
    # Preserve contributor checklist progress when the item text is unchanged.
    checked = re.findall(r"(?m)^- \[[xX]\] (.+)$", previous)
    for item in checked:
        new = new.replace(f"- [ ] {item}\n", f"- [x] {item}\n")
    return before + new.rstrip() + after


def issue_title(ticket: dict):
    return f"[v0.1.0][{ticket['priority']}][MVP-{ticket['id']:02}] {ticket['title']}"


def issue_body(ticket: dict, numbers: dict | None = None):
    numbers = numbers or {}
    deps = ", ".join(f"#{numbers[n]} (MVP-{n:02})" if n in numbers else f"MVP-{n:02}"
                     for n in ticket["deps"]) or "None; ready to start."
    text = (f"## Objective\n\n{ticket['objective']}\n\n"
            f"## Priority\n\n**{ticket['priority']} — {PRIORITIES[ticket['priority']][0]}.** "
            f"{ticket['why']}\n\n"
            f"**Release:** v0.1.0\n\n**Phase:** {ticket['phase']} — {PHASES[ticket['phase']]}\n\n"
            f"## Dependencies\n\n{deps}\n")
    for label, field in (("Requirements", "requirements"), ("Acceptance criteria", "acceptance"),
                         ("Required tests", "tests")):
        text += f"\n## {label}\n\n" + "\n".join(f"- [ ] {s}" for s in ticket[field]) + "\n"
    text += (f"\n## Deliverable\n\n{ticket['deliverable']}\n\n"
             "## Definition of done\n\n"
             "- [ ] Dependencies and all acceptance criteria are satisfied.\n"
             "- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.\n"
             "- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.\n"
             "- [ ] Documentation describes implemented behavior and concrete limitations.\n"
             "- [ ] No unverified item is marked complete; blockers are recorded explicitly.\n")
    return managed(f"MVP-{ticket['id']:02}", text)


def tracker_body(manifest: dict, numbers=None):
    numbers = numbers or {}
    text = manifest["tracker_body"].rstrip() + "\n\n## Implementation tickets\n"
    for phase, name in PHASES.items():
        text += f"\n### Phase {phase} — {name}\n\n"
        for ticket in manifest["tickets"]:
            if ticket["phase"] != phase:
                continue
            key = ticket["id"]
            link = f"#{numbers[key]}" if key in numbers else f"MVP-{key:02}"
            text += f"- [ ] {link} — **{ticket['priority']}** — {ticket['title']}\n"
    return managed("TRACKER", text)


def render(manifest: dict):
    directory = ROOT / "docs/specifications/mvp-tickets"
    directory.mkdir(parents=True, exist_ok=True)
    for ticket in manifest["tickets"]:
        (directory / f"MVP-{ticket['id']:02}.md").write_text(
            "# " + issue_title(ticket) + "\n\n" + issue_body(ticket), encoding="utf-8")
    (directory / "TRACKER.md").write_text(
        "# " + manifest["tracker_title"] + "\n\n" + tracker_body(manifest), encoding="utf-8")
    index = ("# CAMLO v0.1.0 — MVP Delivery Backlog\n\n"
             "40 implementation tickets and one delivery tracker. All are required for this release. "
             "These are specifications, not claims of implemented features.\n\n"
             "| Priority | Meaning | Tickets |\n| --- | --- | --- |\n")
    for p, (meaning, _) in PRIORITIES.items():
        index += f"| {p} | {meaning} | {sum(t['priority'] == p for t in manifest['tickets'])} |\n"
    index += ("\nPriorities describe urgency, while dependencies determine execution order. "
              "P2 tickets remain mandatory before release.\n\n"
              "[Delivery tracker](mvp-tickets/TRACKER.md) · "
              "[Target GitHub board](https://github.com/orgs/GomuDevelopers/projects/1/views/1)\n\n"
              "| Ticket | Phase | Priority | Objective | Depends on |\n| --- | --- | --- | --- | --- |\n")
    for t in manifest["tickets"]:
        deps = ", ".join(f"[MVP-{n:02}](mvp-tickets/MVP-{n:02}.md)" for n in t["deps"]) or "—"
        index += (f"| [MVP-{t['id']:02}](mvp-tickets/MVP-{t['id']:02}.md) | "
                  f"{t['phase']} — {PHASES[t['phase']]} | {t['priority']} | {t['title']} | {deps} |\n")
    index += ("\n## Coverage\n\n"
              "| Requested area | Primary tickets |\n| --- | --- |\n"
              "| Runtime and model lifecycle | MVP-07–12 |\n"
              "| Twelve harness components | MVP-02–03, MVP-09, MVP-13–20, MVP-24, MVP-26 |\n"
              "| Code context, index and optional LSP | MVP-20–23 |\n"
              "| Approved code repair and validation | MVP-24–27 |\n"
              "| All eight CLI commands | MVP-04, MVP-07–08, MVP-27–29, MVP-34 |\n"
              "| Native terminal UX and keyboard controls | MVP-29–32 |\n"
              "| Bilingual and offline workflows | MVP-12, MVP-28, MVP-35, MVP-37, MVP-39 |\n"
              "| Scientific evaluation and CPU/RAM evidence | MVP-33–35 |\n"
              "| Unit, integration, generative and adversarial tests | All tickets; cross-component gate MVP-36 |\n"
              "| CI, packages, licenses and release | MVP-05–06, MVP-37–40 |\n\n"
              "## Publishing and verification\n\n"
              "The managed publisher creates or updates only its own marked issue regions, preserves "
              "external notes/assignees/state/extra labels, links actual dependency issue numbers, "
              "and reads every issue back to verify its title, body, priority and phase labels. "
              "A workflow run performs publication with the repository token.\n\n"
              "```bash\npython3 scripts/publish_mvp_backlog.py --render\n"
              "python3 -m unittest discover -s tests/automation -v\n"
              "# Requires a GitHub token with repository Issues write permission:\n"
              "python3 scripts/publish_mvp_backlog.py --publish --sync-project\n```\n\n"
              "Set GITHUB_TOKEN for issue publication. Organization Projects may require a separate "
              "CAMLO_PROJECTS_TOKEN with access to the target organization project and repository. "
              "The workflow can use that repository secret when configured; it never prints tokens. "
              "Project failures are reported separately from verified issue publication. "
              "Existing project fields and statuses are preserved; Priority is set only when a matching "
              "existing single-select option is available.\n\n"
              "Source: [ticket manifest](mvp-v0.1.0-tickets.json). Re-render after changing it.\n")
    (ROOT / "docs/specifications/mvp-v0.1.0-backlog.md").write_text(index, encoding="utf-8")


def sync_project(api: GitHub, manifest: dict, issues: list):
    query = """query($owner:String!,$number:Int!){organization(login:$owner){projectV2(number:$number){
      id title url fields(first:100){nodes{... on ProjectV2SingleSelectField{id name options{id name}}}}}}}"""
    data = api.graphql(query, {"owner": manifest["project_owner"], "number": manifest["project_number"]})
    project = (data.get("organization") or {}).get("projectV2")
    if not project:
        raise PublishError("Target organization project is unavailable to this token")
    priority = next((f for f in project["fields"]["nodes"]
                     if f.get("name", "").lower() in ("priority", "priorité")), None)
    options = {}
    if priority:
        for option in priority["options"]:
            match = re.match(r"^(P[012])(?:$|[\s:—-])", option["name"])
            if match:
                options[match[1]] = option["id"]
    add_query = """mutation($input:AddProjectV2ItemByIdInput!){addProjectV2ItemById(input:$input){item{id}}}"""
    edit_query = """mutation($input:UpdateProjectV2ItemFieldValueInput!){updateProjectV2ItemFieldValue(input:$input){projectV2Item{id}}}"""
    for issue in issues:
        item = api.graphql(add_query, {"input": {"projectId": project["id"], "contentId": issue["node_id"]}})
        item_id = item["addProjectV2ItemById"]["item"]["id"]
        value = issue["priority"]
        if priority and value in options:
            api.graphql(edit_query, {"input": {"projectId": project["id"], "itemId": item_id,
                        "fieldId": priority["id"], "value": {"singleSelectOptionId": options[value]}}})
    # Verify membership and any priority field we updated, with pagination.
    query = """query($id:ID!,$after:String){node(id:$id){... on ProjectV2{items(first:100,after:$after){
      nodes{content{... on Issue{url}} fieldValues(first:100){nodes{... on ProjectV2ItemFieldSingleSelectValue{
      name field{... on ProjectV2SingleSelectField{id}}}}}} pageInfo{hasNextPage endCursor}}}}}"""
    members, after = {}, None
    while True:
        page = api.graphql(query, {"id": project["id"], "after": after})["node"]["items"]
        for node in page["nodes"]:
            url = (node.get("content") or {}).get("url")
            if url:
                members[url] = node
        if not page["pageInfo"]["hasNextPage"]:
            break
        after = page["pageInfo"]["endCursor"]
    for issue in issues:
        node = members.get(issue["url"])
        if not node:
            raise PublishError(f"Project membership verification failed: {issue['url']}")
        if priority and issue["priority"] in options:
            selected = [v.get("name", "") for v in node["fieldValues"]["nodes"]
                        if (v.get("field") or {}).get("id") == priority["id"]]
            if not any(re.match(rf"^{issue['priority']}(?:$|[\s:—-])", v) for v in selected):
                raise PublishError("Project priority verification failed")
    return {"status": "verified", "url": project["url"], "count": len(issues),
            "priority_field": bool(priority), "priority_options": sorted(options)}


def publish(api: GitHub, manifest: dict):
    base = f"/repos/{manifest['repository']}"
    existing = api.pages(base + "/issues?state=all")
    found = {}
    for issue in existing:
        if "pull_request" in issue:
            continue
        keys = re.findall(r"<!-- camlo-mvp:0\.1\.0:(TRACKER|MVP-\d{2}) -->", issue.get("body") or "")
        for key in keys:
            if key in found:
                raise PublishError(f"Duplicate managed issue {key}; reconcile before continuing")
            found[key] = issue
    label_specs = {f"priority:{p}": (description, color) for p, (description, color) in PRIORITIES.items()}
    label_specs["release:v0.1.0"] = ("Required for CAMLO Code v0.1.0", "5319e7")
    for phase, name in PHASES.items():
        label_specs[f"phase:{phase:02}"] = (f"Phase {phase}: {name}", "1d76db")
    known = {label["name"] for label in api.pages(base + "/labels")}
    for name, (description, color) in label_specs.items():
        if name not in known:
            api.request("POST", base + "/labels", {"name": name, "description": description, "color": color})
    milestones = api.pages(base + "/milestones?state=all")
    milestone = next((m for m in milestones if m["title"] == "v0.1.0"), None)
    if milestone is None:
        milestone = api.request("POST", base + "/milestones", {"title": "v0.1.0",
            "description": "CAMLO Code: local single-model engineering assistant MVP"})

    def ensure(key, title, body, labels):
        old = found.get(key)
        if old is None:
            if any(i["title"] == title for i in existing):
                raise PublishError(f"Unmanaged title collision: {title}")
            result = api.request("POST", base + "/issues", {"title": title, "body": body,
                                 "labels": labels, "milestone": milestone["number"]})
        else:
            body = replace_managed(old["body"], key, body)
            labels = sorted(set(labels) | {label["name"] for label in old["labels"]})
            changes = {}
            if old["title"] != title:
                changes["title"] = title
            if old["body"] != body:
                changes["body"] = body
            if set(labels) != {label["name"] for label in old["labels"]}:
                changes["labels"] = labels
            if not old.get("milestone") or old["milestone"]["number"] != milestone["number"]:
                changes["milestone"] = milestone["number"]
            result = api.request("PATCH", base + f"/issues/{old['number']}", changes) if changes else old
        found[key] = result
        return result

    tracker = found.get("TRACKER") or ensure(
        "TRACKER", manifest["tracker_title"], tracker_body(manifest),
        ["priority:P0", "release:v0.1.0"])
    numbers = {t["id"]: found[f"MVP-{t['id']:02}"]["number"]
               for t in manifest["tickets"] if f"MVP-{t['id']:02}" in found}
    for ticket in manifest["tickets"]:
        key = f"MVP-{ticket['id']:02}"
        result = ensure(key, issue_title(ticket), issue_body(ticket, numbers),
                        [f"priority:{ticket['priority']}", "release:v0.1.0", f"phase:{ticket['phase']:02}"])
        numbers[ticket["id"]] = result["number"]
        print(f"Published {key}: {result['html_url']}", flush=True)
    # A second pass resolves forward dependencies to real GitHub issue numbers.
    for ticket in manifest["tickets"]:
        ensure(f"MVP-{ticket['id']:02}", issue_title(ticket), issue_body(ticket, numbers),
               [f"priority:{ticket['priority']}", "release:v0.1.0", f"phase:{ticket['phase']:02}"])
    tracker = ensure("TRACKER", manifest["tracker_title"], tracker_body(manifest, numbers),
                     ["priority:P0", "release:v0.1.0"])
    expected = [("TRACKER", manifest["tracker_title"], tracker_body(manifest, numbers), "P0", None)]
    expected.extend((f"MVP-{t['id']:02}", issue_title(t), issue_body(t, numbers), t["priority"], t["phase"])
                    for t in manifest["tickets"])
    verified = []
    for key, title, body, priority, phase in expected:
        issue = api.request("GET", base + f"/issues/{found[key]['number']}")
        labels = {label["name"] for label in issue["labels"]}
        required = {f"priority:{priority}", "release:v0.1.0"}
        if phase:
            required.add(f"phase:{phase:02}")
        normalized_body = re.sub(r"(?m)^- \[[xX]\]", "- [ ]", issue["body"])
        if (issue["title"] != title or body.rstrip() not in normalized_body
                or not required <= labels or not issue.get("milestone")
                or issue["milestone"]["number"] != milestone["number"]):
            raise PublishError(f"Online content verification failed for {key}")
        verified.append({"key": key, "number": issue["number"], "url": issue["html_url"],
                         "node_id": issue["node_id"], "priority": priority})
    return {"issues_status": "verified", "tracker": tracker["html_url"], "issues": verified}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--render", action="store_true", help="render local Markdown; no network")
    parser.add_argument("--publish", action="store_true", help="publish and read back all managed issues")
    parser.add_argument("--sync-project", action="store_true", help="add and verify issues in the target project")
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    if not args.render and not args.publish:
        parser.error("choose --render or --publish")
    if args.sync_project and not args.publish:
        parser.error("--sync-project requires --publish")
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    validate(manifest)
    if args.render:
        render(manifest)
        print("Rendered 40 implementation tickets, tracker and index")
    if not args.publish:
        return 0
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if not token:
        raise PublishError("Set GITHUB_TOKEN or GH_TOKEN with repository Issues write access")
    report = publish(GitHub(token), manifest)
    status = 0
    if args.sync_project:
        try:
            report["project"] = sync_project(GitHub(os.environ.get("CAMLO_PROJECTS_TOKEN") or token),
                                             manifest, report["issues"])
        except PublishError as exc:
            report["project"] = {"status": "blocked", "reason": str(exc)}
            status = 2
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2), flush=True)
    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_path:
        summary = (f"## CAMLO MVP publication\n\nVerified {len(report['issues'])} issues online.\n\n"
                   f"Delivery tracker: {report['tracker']}\n\n"
                   f"Project: {json.dumps(report.get('project', {'status': 'not requested'}))}\n\n")
        summary += "\n".join(f"- {i['priority']} {i['key']}: {i['url']}" for i in report["issues"])
        with open(summary_path, "a", encoding="utf-8") as stream:
            stream.write(summary + "\n")
    return status


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (PublishError, ValueError, KeyError) as error:
        print(f"Publication stopped: {error}", file=sys.stderr)
        sys.exit(1)
