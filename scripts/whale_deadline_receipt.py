#!/usr/bin/env python3
"""Record one fresh R7.3 deadline-boundary witness in the Pages build."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess


WITNESS = "tests::ship_deadline_is_exclusive"
CARGO = (
    "cargo", "test", "--locked", "--color", "never", "-p", "shoal-sim",
    "--example", "whale_watch", "--", "--exact", WITNESS,
)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify_pass(status, transcript):
    """Reject a successful exit that does not prove the exact test ran."""
    lines = transcript.splitlines()
    require(status == 0, "deadline test command failed")
    require(lines.count("running 1 test") == 1, "expected one test execution")
    require(lines.count(f"test {WITNESS} ... ok") == 1, "named witness did not pass")
    summary = r"test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out; .*"
    require(sum(bool(re.fullmatch(summary, line)) for line in lines) == 1,
            "test summary does not prove one passing, non-ignored test")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_checkout(revision):
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    require(head == revision, f"checked out {head}, expected {revision}")
    dirty = subprocess.check_output(
        ["git", "status", "--porcelain", "--untracked-files=no"], text=True
    )
    require(not dirty, "tracked source changes invalidate the build receipt")


def matching_digest(audited, packaged):
    audited_sha = digest(audited)
    require(digest(packaged) == audited_sha, "staged recording differs from audited input")
    return audited_sha


def write_receipt(args):
    args.receipt.unlink(missing_ok=True)
    args.transcript.unlink(missing_ok=True)
    check_checkout(args.revision)
    sha = matching_digest(args.audited, args.packaged)
    run = subprocess.run(CARGO, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
    args.transcript.parent.mkdir(parents=True, exist_ok=True)
    args.transcript.write_bytes(run.stdout)
    verify_pass(run.returncode, run.stdout.decode("utf-8"))
    check_checkout(args.revision)
    require(matching_digest(args.audited, args.packaged) == sha,
            "the recordings changed during the test")
    info = {
        "schema_version": 1,
        "requirement": "R7.3",
        "scope": "Strict deadline boundary only; surface fallback is not covered here.",
        "build": {
            "commit": args.revision,
            "github_repository": os.getenv("GITHUB_REPOSITORY"),
            "github_run_id": os.getenv("GITHUB_RUN_ID"),
            "github_run_attempt": os.getenv("GITHUB_RUN_ATTEMPT"),
            "github_job": os.getenv("GITHUB_JOB"),
            "rustc": subprocess.check_output(["rustc", "-vV"], text=True).splitlines(),
            "profile": "test",
            "features": "default",
            "locked": True,
        },
        "recording": {"file": args.packaged.name, "sha256": sha},
        "test": {
            "name": WITNESS, "command": list(CARGO), "outcome": "passed",
            "transcript_sha256": digest(args.transcript),
        },
    }
    args.receipt.write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", required=True)
    for arg in ("audited", "packaged", "receipt", "transcript"):
        parser.add_argument(f"--{arg}", required=True, type=Path)
    try:
        write_receipt(parser.parse_args())
    except (OSError, ValueError, subprocess.CalledProcessError) as e:
        parser.exit(1, f"Whale deadline receipt blocked: {e}\n")


if __name__ == "__main__":
    main()
