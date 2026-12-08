"""Checks the requirements tree and requirement <-> test links in both directions.

Tree rules: L1 cites a SOURCE and has no parent; every other requirement has
a parent exactly one level up; only leaves name a VERIFICATION method; a
parent is Implemented only when all of its children are.

Test links: a test cites a leaf with `@relation(<UID>, scope=function)` in
its doc comment, directly above the test. Each Implemented leaf has at least
one citing test; each citation names an existing, Implemented leaf.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEVELS = {"L1": 1, "L2": 2, "L3": 3}
# Rust doc comments or Python comments only — not prose that mentions the marker.
MARKER = re.compile(r"^\s*(?:///|#)\s*@relation\(([^,)\s]+)")
TEST_ATTR = re.compile(r"#\[(test|kani::proof)\]|proptest!")
PY_TEST = re.compile(r"^def test_")
LOOKAHEAD_LINES = 6


def field(block, name):
    m = re.search(rf"^{name}: (.+)", block, re.M)
    return m.group(1).strip() if m else None


def load_requirements():
    reqs = {}
    for path in sorted((ROOT / "requirements").glob("*.sdoc")):
        for block in path.read_text().split("[REQUIREMENT]")[1:]:
            uid = field(block, "UID")
            reqs[uid] = {
                "level": LEVELS[field(block, "LEVEL")],
                "status": field(block, "STATUS"),
                "source": field(block, "SOURCE"),
                "verification": field(block, "VERIFICATION"),
                "parent": field(block, "  VALUE"),
            }
    return reqs


def collect_markers(path, errors, is_test_line):
    """Adds each @relation above a test in path into the cited map."""
    cited = {}
    lines = path.read_text().splitlines()
    for i, line in enumerate(lines):
        m = MARKER.search(line)
        if not m:
            continue
        where = f"{path.relative_to(ROOT)}:{i + 1}"
        following = lines[i + 1 : i + 1 + LOOKAHEAD_LINES]
        if not any(is_test_line(f) for f in following):
            errors.append(f"{where}: @relation is not directly above a test")
            continue
        cited.setdefault(m.group(1), []).append(where)
    return cited


def load_citations(errors):
    """Maps each cited UID to the test locations that cite it."""
    cited = {}
    for path in sorted((ROOT / "crates").rglob("*.rs")):
        for uid, where in collect_markers(
            path, errors, lambda f: bool(TEST_ATTR.search(f))
        ).items():
            cited.setdefault(uid, []).extend(where)
    for path in sorted((ROOT / "scripts").rglob("*.py")):
        for uid, where in collect_markers(
            path, errors, lambda f: bool(PY_TEST.search(f))
        ).items():
            cited.setdefault(uid, []).extend(where)
    return cited


def check_tree(reqs, parents, errors):
    for uid, r in reqs.items():
        if r["level"] == 1:
            if r["parent"]:
                errors.append(f"{uid}: L1 must not have a parent")
            if not r["source"]:
                errors.append(f"{uid}: L1 must cite a SOURCE")
        elif r["parent"] not in reqs:
            errors.append(f"{uid}: parent {r['parent']} does not exist")
        elif reqs[r["parent"]]["level"] != r["level"] - 1:
            errors.append(f"{uid}: parent {r['parent']} is not one level up")

        is_leaf = uid not in parents
        if is_leaf and not r["verification"]:
            errors.append(f"{uid}: leaf names no VERIFICATION method")
        if not is_leaf and r["verification"]:
            errors.append(f"{uid}: only leaves name a VERIFICATION method")

    for uid, r in reqs.items():
        if r["parent"] in reqs and r["status"] != "Implemented":
            if reqs[r["parent"]]["status"] == "Implemented":
                errors.append(
                    f"{r['parent']}: Implemented, but child {uid} is not"
                )


def check_links(reqs, parents, cited, errors):
    for uid, r in reqs.items():
        is_leaf = uid not in parents
        if is_leaf and r["status"] == "Implemented" and uid not in cited:
            errors.append(f"{uid}: Implemented, but no test cites it")

    for uid, where in sorted(cited.items()):
        if uid not in reqs:
            errors.append(f"{where[0]}: cites unknown requirement {uid}")
        elif uid in parents:
            errors.append(f"{where[0]}: cites {uid}, which is not a leaf")
        elif reqs[uid]["status"] != "Implemented":
            errors.append(f"{where[0]}: cites {uid}; mark it Implemented")


def main():
    reqs = load_requirements()
    parents = {r["parent"] for r in reqs.values() if r["parent"]}
    errors = []
    cited = load_citations(errors)
    check_tree(reqs, parents, errors)
    check_links(reqs, parents, cited, errors)

    if errors:
        print("\n".join(errors))
        sys.exit(1)

    leaves = [uid for uid in reqs if uid not in parents]
    done = [uid for uid in leaves if reqs[uid]["status"] == "Implemented"]
    tests = sum(len(w) for w in cited.values())
    print(
        f"trace OK: {len(reqs)} requirements, {len(leaves)} leaves, "
        f"{len(done)} implemented and verified by {tests} tests"
    )


if __name__ == "__main__":
    main()
