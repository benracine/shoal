"""Regression checks for the requirements source checker."""

import contextlib
import io
from pathlib import Path
import re
import shutil
import tempfile
import unittest
from unittest.mock import patch

import check_trace
import render_docs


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


class WitnessLinks(unittest.TestCase):
    def test_chapter_links_to_each_named_witness_at_build_commit(self):
        chapter = "docs/whale-watch-verification.md"
        markdown = (render_docs.ROOT / chapter).read_text()
        names = re.findall(r"#test-(\w+)\)", markdown)
        self.assertEqual(len(set(names)), 7)
        revision = "b" * 40
        base = f"{render_docs.GITHUB}/blob/{revision}"
        with patch.object(render_docs, "GITHUB_BLOB", base):
            rendered = render_docs.book_source(markdown, chapter)
        links = re.findall(re.escape(base) + r"/(crates/[^\s)]+\.rs)#L(\d+)\)", rendered)
        self.assertEqual(len(links), len(names))
        for name, (source, line) in zip(names, links, strict=True):
            lines = (render_docs.ROOT / source).read_text().splitlines()
            self.assertTrue(lines[int(line) - 1].strip().startswith(f"fn {name}("))

    def test_witness_moves_with_source_lines(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "fixture.rs"
            declaration = "    #[test]\n    fn sample() {}\n"
            for shift in (0, 3):
                source.write_text("\n" * shift + declaration)
                self.assertEqual(render_docs.rust_test_line(source, "sample"), 2 + shift)

    def test_missing_or_duplicate_witness_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "fixture.rs"
            for contents, count in (
                ("fn sample() {}\n", 0),
                ("#[test]\nfn sample() {}\n" * 2, 2),
            ):
                source.write_text(contents)
                with self.assertRaisesRegex(ValueError, f"sample, found {count}"):
                    render_docs.rust_test_line(source, "sample")
