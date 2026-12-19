"""Checks the requirements tree and requirement <-> test links in both directions.

Tree rules: L1 cites a SOURCE and has no parent; every other requirement has
a parent exactly one level up; only leaves name a VERIFICATION method; a
parent is Implemented only when all of its children are.

NPR 7150.2D foothold: every leaf cites exactly one Design component; every
hazard-mitigating leaf cites a Hazard; Hazard and Design UIDs must exist.

Test links: a test cites a leaf with `@relation(<UID>, scope=function)` in
its doc comment, directly above the test. Each Implemented leaf has at least
one citing test; each citation names an existing, Implemented leaf.
"""

from __future__ import annotations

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
RELATION = re.compile(
    r"- TYPE: (Parent|File)\n"
    r"(?:  VALUE: ([^\n]+)\n)?"
    r"(?:  ROLE: ([^\n]+)\n)?",
)


def field(block: str, name: str) -> str | None:
    m = re.search(rf"^{name}: (.+)", block, re.M)
    return m.group(1).strip() if m else None


def parse_relations(block: str) -> list[tuple[str, str | None, str | None]]:
    """Returns (type, role, value) triples from a node block."""
    return [
        (m.group(1), m.group(3), m.group(2)) for m in RELATION.finditer(block)
    ]


def load_nodes(errors):
    """Loads REQUIREMENT, HAZARD, and DESIGN nodes from requirements/."""
    reqs: dict[str, dict] = {}
    hazards: set[str] = set()
    designs: set[str] = set()
    declared: dict[str, Path] = {}
    for path in sorted((ROOT / "requirements").glob("*.sdoc")):
        text = path.read_text()
        for kind, store in (
            ("REQUIREMENT", reqs),
            ("HAZARD", None),
            ("DESIGN", None),
        ):
            parts = text.split(f"[{kind}]")[1:]
            for block in parts:
                uid = field(block, "UID")
                if uid is None:
                    continue
                relative = path.relative_to(ROOT)
                if uid in declared:
                    errors.append(f"{uid}: duplicate ID in {declared[uid]} and {relative}")
                    continue
                declared[uid] = relative
                if kind == "HAZARD":
                    hazards.add(uid)
                    continue
                if kind == "DESIGN":
                    designs.add(uid)
                    continue
                rels = parse_relations(block)
                parent = next(
                    (
                        value
                        for typ, role, value in rels
                        if typ == "Parent" and role is None and value
                    ),
                    None,
                )
                hazard_ids = [
                    value
                    for typ, role, value in rels
                    if typ == "Parent" and role == "Hazard" and value
                ]
                design_ids = [
                    value
                    for typ, role, value in rels
                    if typ == "Parent" and role == "Design" and value
                ]
                store[uid] = {
                    "level": LEVELS[field(block, "LEVEL")],
                    "status": field(block, "STATUS"),
                    "source": field(block, "SOURCE"),
                    "verification": field(block, "VERIFICATION"),
                    "parent": parent,
                    "hazards": hazard_ids,
                    "designs": design_ids,
                }
    return reqs, hazards, designs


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


def check_tree(reqs, parents, hazards, designs, errors):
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

        if is_leaf:
            if len(r["designs"]) != 1:
                errors.append(
                    f"{uid}: leaf must cite exactly one Design component"
                )
            else:
                design = r["designs"][0]
                if design not in designs:
                    errors.append(f"{uid}: unknown Design {design}")
            for hazard in r["hazards"]:
                if hazard not in hazards:
                    errors.append(f"{uid}: unknown Hazard {hazard}")
        else:
            if r["designs"]:
                errors.append(f"{uid}: only leaves cite Design")
            if r["hazards"]:
                errors.append(f"{uid}: only leaves cite Hazard")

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
    errors = []
    reqs, hazards, designs = load_nodes(errors)
    parents = {r["parent"] for r in reqs.values() if r["parent"]}
    cited = load_citations(errors)
    check_tree(reqs, parents, hazards, designs, errors)
    check_links(reqs, parents, cited, errors)

    if errors:
        print("\n".join(errors))
        sys.exit(1)

    leaves = [uid for uid in reqs if uid not in parents]
    done = [uid for uid in leaves if reqs[uid]["status"] == "Implemented"]
    tests = sum(len(w) for w in cited.values())
    hazard_links = sum(len(reqs[uid]["hazards"]) for uid in leaves)
    print(
        f"trace OK: {len(reqs)} requirements, {len(leaves)} leaves, "
        f"{len(done)} implemented leaves and {tests} test citations; "
        f"{len(hazards)} hazards, {len(designs)} design components, "
        f"{hazard_links} hazard mitigations"
    )


if __name__ == "__main__":
    main()
