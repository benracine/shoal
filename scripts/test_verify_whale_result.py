"""Make sure a successful audit cannot hide a release or result mismatch."""
from copy import deepcopy
import json
import unittest

from verify_whale_result import BASELINE, check_release, compare


class ReleaseParity(unittest.TestCase):
    def setUp(self):
        self.evidence = json.loads(BASELINE.read_text(encoding="utf-8"))
        self.hosted = deepcopy(self.evidence) | {"sha256": "published"}
        self.receipt = {"build": {"commit": "checkout"}, "recording": {"sha256": "published"}}

    def test_accepts_same_result_without_requiring_same_local_bytes(self):
        check_release(self.evidence | {"sha256": "local"}, self.hosted, self.receipt, "checkout")

    def test_changed_time_fails_even_if_deadline_verdict_is_unchanged(self):
        self.evidence["review_ready_s"]["ridge_window"]["relay"] += 1
        with self.assertRaisesRegex(ValueError, "result changed"):
            compare(self.evidence, self.hosted)

    def test_wrong_release_commit_fails(self):
        with self.assertRaisesRegex(ValueError, "different commits"):
            check_release(self.evidence, self.hosted, self.receipt, "other")

    def test_hosted_ledger_must_match_receipt(self):
        self.hosted["sha256"] = "different"
        with self.assertRaisesRegex(ValueError, "does not match"):
            check_release(self.evidence, self.hosted, self.receipt, "checkout")


if __name__ == "__main__":
    unittest.main()
