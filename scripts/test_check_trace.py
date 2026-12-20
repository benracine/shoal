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


class RustdocLanding(unittest.TestCase):
    def test_guide_links_point_to_current_source_and_embedded_reference_loads(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            crate = root / "shoal_sim"
            crate.mkdir()
            sample = crate / "index.html"
            sample.write_text('<head></head><section id="main-content"></section>')
            with patch.object(render_docs, "WHALE_WATCH", True):
                render_docs.add_rustdoc_navigation(root)
            landing = (root / "index.html").read_text()
            self.assertIn('src="./shoal_sim/"', landing)
            self.assertIn('href="../shoal-theme.css"', sample.read_text())
            self.assertIn('href="../../navigation.css"', sample.read_text())
            self.assertTrue((root / "shoal-theme.css").is_file())
            links = re.findall(r'href="[^"]+/blob/[^/]+/(crates/[^"#]+)#L(\d+)"', landing)
            self.assertEqual(len(links), 3)
            for (path, line), name in zip(links, ("deliver", "in_window", "write"), strict=True):
                source = (render_docs.ROOT / path).read_text().splitlines()
                self.assertIn(f"fn {name}(", source[int(line) - 1])
