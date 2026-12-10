"""Inject the shared docs chrome into StrictDoc HTML under site/dist/requirements.

Requirements is chapter 7 in the reading path (Principles neighbors Research).
Pages get the same sticky docs-chrome strip, Chapter N of M marker, and
Previous/Next page-turns as the prose chapters. StrictDoc's own tree stays below.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

# Allow `python3 scripts/inject_reqs_chrome.py` without installing a package.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from render_docs import (  # noqa: E402
    chapter_meta,
    chapter_pager_from_site,
    docs_chrome_from_site,
    docs_keys_script_from_site,
)

PAGE_ID = "requirements"

# Prior injects (thin three-link bar or full docs-chrome). Replace so rebuilds
# land IA and chapter-pager changes cleanly.
EXISTING_CHROME = re.compile(
    r'<header class="bar(?:\s+docs-chrome)?">.*?</header>\s*',
    flags=re.S,
)
EXISTING_CHAPTER_META = re.compile(
    r'<p class="chapter-meta">Chapter \d+ of \d+</p>\s*',
)
EXISTING_CHAPTER_NAV = re.compile(
    r'<nav class="chapter-nav" aria-label="Chapter">.*?</nav>\s*',
    flags=re.S,
)
EXISTING_KEYS = re.compile(
    r'\s*<script[^>]*\bsrc=["\'][^"\']*docs-keys\.js["\'][^>]*>\s*</script>\s*',
    flags=re.I,
)


def site_prefix(path: Path, reqs_root: Path) -> str:
    """Prefix from this HTML file up to the Pages site root."""
    rel = path.relative_to(reqs_root)
    return "../" * len(rel.parts)


def inject(path: Path, reqs_root: Path) -> bool:
    text = path.read_text()
    site = site_prefix(path, reqs_root)
    chrome = docs_chrome_from_site(site=site, page_id=PAGE_ID)
    meta = chapter_meta(page_id=PAGE_ID)
    pager = chapter_pager_from_site(site=site, page_id=PAGE_ID)
    keys = docs_keys_script_from_site(site=site)

    original = text
    nav_css = f'<link rel="stylesheet" href="{site}navigation.css">'
    if nav_css not in text:
        text, count = re.subn(r"</head>", nav_css + "\n</head>", text, count=1, flags=re.I)
        if count != 1:
            raise SystemExit(f"could not link shared navigation styles in {path}")
    if EXISTING_CHROME.search(text):
        text = EXISTING_CHROME.sub(chrome + "\n", text, count=1)
    else:
        text, n = re.subn(
            r"(<body[^>]*>)",
            r"\1\n" + chrome,
            text,
            count=1,
            flags=re.I,
        )
        if n != 1:
            raise SystemExit(f"could not find <body> in {path}")

    # Chapter marker sits just under the sticky strip.
    text = EXISTING_CHAPTER_META.sub("", text)
    text = text.replace(chrome, chrome + "\n" + meta, 1)

    # Page-turn sits after StrictDoc main content when present, else before </body>.
    text = EXISTING_CHAPTER_NAV.sub("", text)
    if re.search(r"</main>", text, flags=re.I):
        text, n = re.subn(
            r"</main>",
            pager + "\n    </main>",
            text,
            count=1,
            flags=re.I,
        )
        if n != 1:
            raise SystemExit(f"could not place chapter pager in {path}")
    else:
        text, n = re.subn(
            r"</body>",
            pager + "\n</body>",
            text,
            count=1,
            flags=re.I,
        )
        if n != 1:
            raise SystemExit(f"could not place chapter pager before </body> in {path}")

    text = EXISTING_KEYS.sub("\n", text)
    text, n = re.subn(
        r"</body>",
        keys + "\n</body>",
        text,
        count=1,
        flags=re.I,
    )
    if n != 1:
        raise SystemExit(f"could not place docs-keys script before </body> in {path}")

    if text == original:
        return False
    path.write_text(text)
    return True


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/requirements")
    if not root.is_dir():
        raise SystemExit(f"missing {root}")
    changed = 0
    for path in sorted(root.rglob("*.html")):
        if inject(path, root):
            changed += 1
    print(f"injected docs chrome into {changed} requirements pages under {root}")


if __name__ == "__main__":
    main()
