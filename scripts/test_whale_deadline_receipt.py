"""Negative controls for the Pages deadline witness receipt."""

from argparse import Namespace
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from whale_deadline_receipt import WITNESS, matching_digest, verify_pass, write_receipt


PASS = (
    f"running 1 test\ntest {WITNESS} ... ok\n"
    "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; "
    "finished in 0.00s\n"
)


class ReceiptTest(unittest.TestCase):
    def test_named_pass_is_required(self):
        verify_pass(0, PASS)
        for status, transcript in (
            (1, PASS),
            (0, PASS.replace("running 1 test", "running 0 tests")),
            (0, PASS.replace("... ok", "... ignored")),
            (0, PASS.replace("0 ignored", "1 ignored")),
            (0, PASS.replace(WITNESS, "tests::other")),
            (0, ""),
        ):
            with self.subTest(status=status, transcript=transcript):
                with self.assertRaises(ValueError):
                    verify_pass(status, transcript)

    def test_different_or_missing_packaged_recording_is_rejected(self):
        with TemporaryDirectory() as tmp:
            audited, packaged = (Path(tmp, name) for name in ("audited", "packaged"))
            audited.write_bytes(b"original")
            with self.assertRaises(OSError):
                matching_digest(audited, packaged)
            packaged.write_bytes(b"modified")
            with self.assertRaises(ValueError):
                matching_digest(audited, packaged)

    def test_failed_generation_removes_stale_receipt_and_transcript(self):
        with TemporaryDirectory() as tmp:
            receipt, transcript = (Path(tmp, name) for name in ("receipt", "transcript"))
            receipt.write_text("old receipt", encoding="utf-8")
            transcript.write_text(PASS, encoding="utf-8")
            args = Namespace(receipt=receipt, transcript=transcript, revision="old-commit")
            with patch("whale_deadline_receipt.subprocess.check_output", return_value="new-commit"):
                with self.assertRaisesRegex(ValueError, "new-commit"):
                    write_receipt(args)
            self.assertFalse(receipt.exists())
            self.assertFalse(transcript.exists())
