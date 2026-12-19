"""Regression checks for the requirements source checker."""

import contextlib
import io
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import check_trace


class TraceCheckTest(unittest.TestCase):
    def test_duplicate_requirement_names_both_declarations(self):
        with tempfile.TemporaryDirectory() as target:
            repo = Path(target)
            shutil.copytree(check_trace.ROOT / "requirements", repo / "requirements")
            duplicate = repo / "requirements" / "z-duplicate.sdoc"
            duplicate.write_text(
                "[REQUIREMENT]\nUID: R7\nLEVEL: L1\nSTATUS: Proposed\n"
            )
            with patch.object(check_trace, "ROOT", repo):
                with contextlib.redirect_stdout(io.StringIO()) as output:
                    with self.assertRaises(SystemExit) as result:
                        check_trace.main()

            self.assertEqual(result.exception.code, 1)
            self.assertIn(
                "R7: duplicate ID in requirements/r7-whale-watch.sdoc "
                "and requirements/z-duplicate.sdoc",
                output.getvalue(),
            )
