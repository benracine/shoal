"""Inject the shared shoal top bar into StrictDoc HTML under site/dist/requirements."""

from __future__ import annotations

import re
import sys
from pathlib import Path

BAR = """\
<header class="bar">
  <div class="brand">
    <a class="name" href="{site}">shoal</a>
    <p class="tag">Requirements · hazards, design, verification</p>
  </div>
  <nav>
    <a href="{site}">viewer</a>
    <a href="{site}ops.html">ops</a>
    <a href="{site}docs/">docs</a>
    <a href="{reqs}" aria-current="page">requirements</a>
    <a href="https://github.com/benracine/shoal">code</a>
  </nav>
</header>
"""


def inject(path: Path, reqs_root: Path) -> bool:
    text = path.read_text()
    if 'class="bar"' in text and "Requirements · hazards" in text:
        return False
    rel = path.relative_to(reqs_root)
    # From requirements/a/b.html → ../../ for site root, ../ for requirements root.
    site = "../" * len(rel.parts)
    reqs = "./" if rel.parent == Path(".") else "../" * len(rel.parent.parts)
    bar = BAR.format(site=site, reqs=reqs)
    updated, n = re.subn(
        r"(<body[^>]*>)",
        r"\1\n" + bar,
        text,
        count=1,
        flags=re.I,
    )
    if n != 1:
        raise SystemExit(f"could not find <body> in {path}")
    path.write_text(updated)
    return True


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/requirements")
    if not root.is_dir():
        raise SystemExit(f"missing {root}")
    changed = 0
    for path in sorted(root.rglob("*.html")):
        if inject(path, root):
            changed += 1
    print(f"injected site bar into {changed} requirements pages under {root}")


if __name__ == "__main__":
    main()
