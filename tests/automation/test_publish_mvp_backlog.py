"""No-network tests for the side-effecting backlog publisher."""

import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("publisher", ROOT / "scripts/publish_mvp_backlog.py")
publisher = importlib.util.module_from_spec(spec)
spec.loader.exec_module(publisher)


class FakeGitHub:
    """A stateful service double that retains remote edits across invocations."""

    def __init__(self):
        self.issues = []
        self.labels = []
        self.milestones = []
        self.writes = 0
        self.tamper_read = False

    def pages(self, path):
        if "/issues" in path:
            return copy.deepcopy(self.issues)
        if "/labels" in path:
            return copy.deepcopy(self.labels)
        if "/milestones" in path:
            return copy.deepcopy(self.milestones)
        raise AssertionError(path)

    def request(self, method, path, payload=None):
        if method != "GET":
            self.writes += 1
        if method == "POST" and path.endswith("/labels"):
            self.labels.append(copy.deepcopy(payload))
            return copy.deepcopy(payload)
        if method == "POST" and path.endswith("/milestones"):
            value = dict(payload, number=len(self.milestones) + 1)
            self.milestones.append(value)
            return copy.deepcopy(value)
        if method == "POST" and path.endswith("/issues"):
            n = len(self.issues) + 1
            issue = dict(payload, number=n, node_id=f"I_{n}", state="open", assignees=[],
                         html_url=f"https://github.com/GomuDevelopers/CAMLO/issues/{n}")
            issue["labels"] = [{"name": name} for name in payload["labels"]]
            issue["milestone"] = {"number": payload["milestone"]}
            self.issues.append(issue)
            return copy.deepcopy(issue)
        n = int(path.rsplit("/", 1)[-1])
        issue = self.issues[n - 1]
        if method == "PATCH":
            for key, value in payload.items():
                if key == "labels":
                    value = [{"name": name} for name in value]
                if key == "milestone":
                    value = {"number": value}
                issue[key] = copy.deepcopy(value)
        elif method != "GET":
            raise AssertionError(method)
        result = copy.deepcopy(issue)
        if method == "GET" and self.tamper_read:
            result["body"] = "Truncated or altered remote body"
        return result


class PublisherTests(unittest.TestCase):
    def setUp(self):
        self.manifest = json.loads(publisher.MANIFEST.read_text(encoding="utf-8"))

    def publish(self, api):
        with contextlib.redirect_stdout(io.StringIO()):
            return publisher.publish(api, self.manifest)

    def test_manifest_covers_all_phases_without_cycles(self):
        publisher.validate(self.manifest)
        self.assertEqual({t["phase"] for t in self.manifest["tickets"]}, set(range(1, 8)))
        self.assertEqual(len({publisher.issue_title(t) for t in self.manifest["tickets"]}), 40)

    def test_dependency_cycle_and_missing_acceptance_are_rejected(self):
        invalid = copy.deepcopy(self.manifest)
        invalid["tickets"][0]["deps"] = [2]
        with self.assertRaisesRegex(publisher.PublishError, "Cyclic"):
            publisher.validate(invalid)
        invalid = copy.deepcopy(self.manifest)
        invalid["tickets"][0]["acceptance"] = []
        with self.assertRaises(publisher.PublishError):
            publisher.validate(invalid)

    def test_publish_all_priorities_and_resolve_forward_dependencies(self):
        api = FakeGitHub()
        result = self.publish(api)
        self.assertEqual(result["issues_status"], "verified")
        self.assertEqual(len(api.issues), 41)
        self.assertEqual(len(result["issues"]), 41)
        dispatch = api.issues[15]  # tracker is #1, MVP-15 is #16
        self.assertIn("#17 (MVP-16)", dispatch["body"])
        self.assertIn("#18 (MVP-17)", dispatch["body"])
        for issue in api.issues:
            self.assertIn("## Objective", issue["body"])
            self.assertTrue(any(l["name"].startswith("priority:") for l in issue["labels"]))

    def test_safe_rerun_preserves_external_notes_labels_state_and_assignees(self):
        api = FakeGitHub()
        self.publish(api)
        issue = api.issues[1]
        issue["body"] = "Maintainer note\n\n" + issue["body"] + "\nExternal follow-up\n"
        issue["body"] = issue["body"].replace("- [ ] A clean checkout", "- [x] A clean checkout")
        issue["labels"].append({"name": "team-review"})
        issue["state"] = "closed"
        issue["assignees"] = ["maintainer"]
        before = copy.deepcopy(issue)
        writes = api.writes
        self.publish(api)
        self.assertEqual(len(api.issues), 41)
        self.assertEqual(issue, before)
        self.assertEqual(api.writes, writes)

    def test_duplicate_managed_issue_stops_before_remote_mutation(self):
        api = FakeGitHub()
        self.publish(api)
        api.issues.append(copy.deepcopy(api.issues[1]))
        writes = api.writes
        with self.assertRaisesRegex(publisher.PublishError, "Duplicate managed"):
            self.publish(api)
        self.assertEqual(api.writes, writes)

    def test_unmanaged_title_collision_is_not_overwritten(self):
        api = FakeGitHub()
        api.issues.append({"title": self.manifest["tracker_title"], "body": "User-owned issue"})
        with self.assertRaisesRegex(publisher.PublishError, "Unmanaged title"):
            self.publish(api)
        self.assertEqual(api.issues[0]["body"], "User-owned issue")

    def test_remote_readback_detects_altered_content(self):
        api = FakeGitHub()
        api.tamper_read = True
        with self.assertRaisesRegex(publisher.PublishError, "verification failed"):
            self.publish(api)

    def test_managed_region_preserves_notes_and_rejects_missing_boundaries(self):
        body = publisher.managed("MVP-01", "old")
        updated = publisher.replace_managed("before\n" + body + "after\n", "MVP-01",
                                            publisher.managed("MVP-01", "new"))
        self.assertTrue(updated.startswith("before\n"))
        self.assertTrue(updated.endswith("after\n"))
        self.assertNotIn("old", updated)
        with self.assertRaises(publisher.PublishError):
            publisher.replace_managed("unmarked", "MVP-01", "replacement")


if __name__ == "__main__":
    unittest.main()
