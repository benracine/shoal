"""Verify the local runner's orchestration with deterministic command doubles."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().with_name("local_whale_replay.sh")


class LocalWhaleReplay(unittest.TestCase):
    """Test the shell contract without rebuilding Rust on every Python run."""

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name) / "work tree"
        self.tools = self.root / "tools"
        self.scripts = self.root / "scripts"
        self.tools.mkdir(parents=True)
        self.scripts.mkdir()
        self.runner = self.scripts / SOURCE.name
        shutil.copyfile(SOURCE, self.runner)
        (self.root / "justfile").write_text('rerun_version := "0.45.0"\n')
        self.out = self.root / "output" / "whale"
        self.log = self.root / "commands"
        self.env = os.environ | {
            "PATH": str(self.tools) + os.pathsep + os.environ["PATH"],
            "SHOAL_TEST_LOG": str(self.log),
            "SHOAL_RERUN_STUB_VERSION": "0.45.0",
        }

        self.stub(
            "cargo",
            """printf 'cargo %s\n' "$1" >>"$SHOAL_TEST_LOG"
case "$1" in
    test) test "${SHOAL_FAIL:-}" != test ;;
    run)
        [[ "${SHOAL_FAIL:-}" != run ]] || exit 1
        while [[ "$1" != -- ]]; do shift; done
        printf '{"recording":true}' >"$2"
        shift 2
        for path in "$@"; do printf 'recording' >"$path"; done ;;
    *) exit 1 ;;
esac
""",
        )
        self.stub(
            "rerun",
            """if [[ "$1" == --version ]]; then
    printf 'rerun-cli %s (native)\n' "$SHOAL_RERUN_STUB_VERSION"
else
    test -s "$1"
    printf 'rerun view\n' >>"$SHOAL_TEST_LOG"
fi
""",
        )
        (self.scripts / "verify_whale_result.py").write_text(
            """import os, sys
from pathlib import Path
assert Path(sys.argv[1]).is_file()
if os.getenv("SHOAL_FAIL") == "baseline":
    raise SystemExit("changed result")
print("Evidence ready at shore")
"""
        )
        (self.scripts / "check_whale_recording.py").write_text(
            """import os, sys
from pathlib import Path
with open(os.environ["SHOAL_TEST_LOG"], "a") as log:
    log.write("audit\\n")
assert Path(sys.argv[1]).is_file()
if os.getenv("SHOAL_FAIL") == "audit":
    raise SystemExit("audit failed")
print('{"verified":true}')
"""
        )

    def stub(self, name, body):
        """Install a local command double on the test PATH."""
        path = self.tools / name
        path.write_text("#!/usr/bin/env bash\nset -eu\n" + body)
        path.chmod(0o755)

    def run_replay(self, *args, **overrides):
        """Invoke from outside the checkout to exercise root resolution."""
        return subprocess.run(
            ["bash", str(self.runner), *args],
            cwd=self.root.parent,
            env=self.env | overrides,
            check=False,
            capture_output=True,
            text=True,
        )

    def test_build_tests_generates_audits_and_only_then_publishes(self):
        result = self.run_replay()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.log.read_text().splitlines(), ["cargo test", "cargo run", "audit"])
        self.assertIn("Evidence ready at shore", result.stdout)
        self.assertEqual((self.out / "whale-evidence.json").read_text(), '{"verified":true}\n')
        self.assertCountEqual(
            [path.name for path in self.out.iterdir()],
            ["whale-evidence.json", "whale-recording.json", "whale-watch.rrd"],
        )

    def test_pages_mode_writes_three_recordings(self):
        result = self.run_replay("--all-recordings")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertCountEqual(
            [path.name for path in self.out.glob("*.rrd")],
            ["whale-watch.rrd", "whale-watch-clear.rrd", "whale-watch-partition.rrd"],
        )

    def test_failed_test_generation_or_audit_leaves_prior_files(self):
        names = ("whale-evidence.json", "whale-recording.json", "whale-watch.rrd")
        self.out.mkdir(parents=True)
        for name in names:
            (self.out / name).write_text("prior")
        for phase in ("test", "run", "audit", "baseline"):
            with self.subTest(phase=phase):
                result = self.run_replay(SHOAL_FAIL=phase)
                self.assertNotEqual(result.returncode, 0)
                self.assertCountEqual([path.name for path in self.out.iterdir()], names)
                self.assertTrue(all((self.out / name).read_text() == "prior" for name in names))

    def test_viewer_must_match_the_pin_before_generation(self):
        for version in ("0.45.1", "0x45x0"):
            with self.subTest(version=version):
                result = self.run_replay("--view", SHOAL_RERUN_STUB_VERSION=version)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("Install native Rerun 0.45.0", result.stderr)
                self.assertFalse(self.log.exists())
        result = self.run_replay("--view")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.log.read_text().splitlines(), ["cargo test", "cargo run", "audit", "rerun view"])

    def test_extra_arguments_fail_with_usage(self):
        result = self.run_replay("--view", "other")
        self.assertEqual(result.returncode, 2)
        self.assertIn("Usage:", result.stderr)
        self.assertFalse(self.log.exists())


if __name__ == "__main__":
    unittest.main()
