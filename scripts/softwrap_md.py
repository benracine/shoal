#!/usr/bin/env python3
"""Unwrap hard-wrapped Markdown so the viewer chooses line breaks.

Preserves headings, lists, tables, fences, HTML, and YAML frontmatter.
Joins soft-wrapped prose and blockquote continuations onto one source line.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP_DIRS = {
    ".git",
    ".agents",
    ".cursor",
    ".git-rewrite",
    "node_modules",
    "site/dist",
    "site/node_modules",
    "output",
    "target",
}

LIST_RE = re.compile(r"^(\s*)([-*+]|\d+\.)\s+")
HEADING_RE = re.compile(r"^#{1,6}\s")
BQ_RE = re.compile(r"^(>+)\s?(.*)$")


def should_skip(path: Path) -> bool:
    rel = path.relative_to(ROOT).as_posix()
    return any(rel == d or rel.startswith(d + "/") for d in SKIP_DIRS)


def unwrap_body(text: str) -> str:
    lines = text.splitlines()
    out: list[str] = []
    in_fence = False
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            in_fence = not in_fence
            out.append(line.rstrip())
            continue
        if in_fence:
            out.append(line.rstrip())
            continue
        if not stripped:
            out.append("")
            continue
        if (
            HEADING_RE.match(stripped)
            or stripped.startswith("|")
            or stripped.startswith("<")
            or stripped.startswith("<!--")
            or (stripped.startswith("[") and "]:" in stripped)
            or LIST_RE.match(line)
            or BQ_RE.match(line)
        ):
            out.append(line.rstrip())
            continue
        if out and out[-1] != "":
            out[-1] = f"{out[-1]} {stripped}"
        else:
            out.append(stripped)

    joined: list[str] = []
    i = 0
    while i < len(out):
        m = BQ_RE.match(out[i])
        if not m or out[i].strip() == ">":
            joined.append(out[i])
            i += 1
            continue
        level, body = m.group(1), m.group(2)
        j = i + 1
        while j < len(out):
            m2 = BQ_RE.match(out[j])
            if not m2 or m2.group(1) != level or out[j].strip() == ">":
                break
            body = f"{body} {m2.group(2).strip()}".strip()
            j += 1
        joined.append(f"{level} {body}".rstrip() if body else level)
        i = j

    result = "\n".join(joined)
    if text.endswith("\n"):
        result += "\n"
    return result


def unwrap_file(text: str) -> str:
    if text.startswith("---\n"):
        end = text.find("\n---\n", 4)
        if end != -1:
            return text[: end + 5] + unwrap_body(text[end + 5 :])
    return unwrap_body(text)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "paths",
        nargs="*",
        type=Path,
        help="files to rewrite (default: all repo Markdown)",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="exit 1 if any file would change",
    )
    args = parser.parse_args()
    paths = args.paths or sorted(ROOT.rglob("*.md"))
    dirty = []
    for path in paths:
        path = path.resolve()
        if not path.is_file() or should_skip(path):
            continue
        old = path.read_text()
        new = unwrap_file(old)
        if new == old:
            continue
        dirty.append(path.relative_to(ROOT).as_posix())
        if not args.check:
            path.write_text(new)
    if dirty:
        action = "would rewrite" if args.check else "rewrote"
        print(f"{action} {len(dirty)} files:")
        for name in dirty:
            print(f"  {name}")
        return 1 if args.check else 0
    print("soft-wrap clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
