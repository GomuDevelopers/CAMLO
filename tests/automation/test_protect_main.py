"""Protection verification must reject incomplete or spoofed enforcement."""

import copy
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("protection", ROOT / "scripts/protect_main.py")
protection = importlib.util.module_from_spec(spec)
spec.loader.exec_module(protection)


class ProtectionTests(unittest.TestCase):
    def setUp(self):
        self.policy = json.loads(protection.POLICY.read_text())
        self.actual = copy.deepcopy(self.policy)
        for name in ("enforce_admins", "required_conversation_resolution", "allow_force_pushes", "allow_deletions"):
            self.actual[name] = {"enabled": self.actual[name]}

    def test_complete_response_passes(self):
        protection.verify_policy(self.actual, self.policy)

    def test_review_bypass_or_other_merger_is_rejected(self):
        for section, key, entry in (("restrictions", "users", "another-user"),
                                    ("restrictions", "apps", "automation")):
            with self.subTest(section=section, key=key):
                altered = copy.deepcopy(self.actual)
                altered[section][key].append(entry)
                with self.assertRaises(protection.ProtectionError):
                    protection.verify_policy(altered, self.policy)
        altered = copy.deepcopy(self.actual)
        altered["required_pull_request_reviews"]["bypass_pull_request_allowances"]["users"] = ["rustnew"]
        with self.assertRaises(protection.ProtectionError):
            protection.verify_policy(altered, self.policy)

    def test_missing_admin_owner_review_or_conversation_gate_is_rejected(self):
        for name in ("enforce_admins", "required_conversation_resolution"):
            altered = copy.deepcopy(self.actual)
            altered[name]["enabled"] = False
            with self.subTest(name=name), self.assertRaises(protection.ProtectionError):
                protection.verify_policy(altered, self.policy)
        for name in ("dismiss_stale_reviews", "require_code_owner_reviews"):
            altered = copy.deepcopy(self.actual)
            altered["required_pull_request_reviews"][name] = False
            with self.subTest(name=name), self.assertRaises(protection.ProtectionError):
                protection.verify_policy(altered, self.policy)

    def test_untrusted_check_source_or_non_strict_gate_is_rejected(self):
        altered = copy.deepcopy(self.actual)
        altered["required_status_checks"]["checks"][0]["app_id"] = -1
        with self.assertRaises(protection.ProtectionError):
            protection.verify_policy(altered, self.policy)
        altered = copy.deepcopy(self.actual)
        altered["required_status_checks"]["strict"] = False
        with self.assertRaises(protection.ProtectionError):
            protection.verify_policy(altered, self.policy)

    def test_latest_check_cannot_be_hidden_by_older_success(self):
        checks = []
        for idx, expected in enumerate(self.policy["required_status_checks"]["checks"]):
            checks.append({"name": expected["context"], "app": {"id": expected["app_id"]},
                           "id": idx, "status": "completed", "conclusion": "success"})
        protection.verify_green_checks(checks, self.policy)
        checks.append(dict(checks[0], id=100, conclusion="failure"))
        with self.assertRaises(protection.ProtectionError):
            protection.verify_green_checks(checks, self.policy)

    def test_spoofed_or_missing_success_does_not_enable_protection(self):
        with self.assertRaises(protection.ProtectionError):
            protection.verify_green_checks([], self.policy)
        checks = [{"name": c["context"], "app": {"id": 1}, "id": idx,
                   "status": "completed", "conclusion": "success"}
                  for idx, c in enumerate(self.policy["required_status_checks"]["checks"])]
        with self.assertRaises(protection.ProtectionError):
            protection.verify_green_checks(checks, self.policy)


if __name__ == "__main__":
    unittest.main()
