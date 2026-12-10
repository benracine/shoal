"""Inject the shared docs chrome into the Results board (site/dist/ops.html).

Results is chapter 3 in the reading path. The
board body stays in site/ops.html; chrome, Chapter N of M, and Previous/Next
are generated from the shared contents list at site build so the bar cannot drift.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

# Allow `python3 scripts/inject_ops_chrome.py` without installing a package.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from render_docs import (  # noqa: E402
    chapter_meta,
    chapter_pager_from_site,
    contents_rail,
    docs_chrome_from_site,
    docs_keys_script_from_site,
    nav_href_from_site,
)

PAGE_ID = "results"
# Results lives at the site root next to docs/.
SITE = "./"

EXISTING_CHROME = re.compile(
    r'<header class="bar(?:\s+docs-chrome)?">.*?</header>\s*',
    flags=re.S,
)
EXISTING_RAIL = re.compile(r'<aside class="contents-rail">.*?</aside>\s*', flags=re.S)
EXISTING_CHAPTER_META = re.compile(
    r'<p class="chapter-meta">(?:Chapter \d+ of \d+)?</p>\s*',
)
EXISTING_CHAPTER_NAV = re.compile(
    r'<nav class="chapter-nav" aria-label="Chapter">.*?</nav>\s*',
    flags=re.S,
)
EXISTING_KEYS = re.compile(
    r'\s*<script[^>]*\bsrc=["\'][^"\']*docs-keys\.js["\'][^>]*>\s*</script>\s*',
    flags=re.I,
)


def inject(path: Path) -> bool:
    text = path.read_text()
    chrome = docs_chrome_from_site(site=SITE, page_id=PAGE_ID)
    meta = chapter_meta(page_id=PAGE_ID)
    pager = chapter_pager_from_site(site=SITE, page_id=PAGE_ID)
    keys = docs_keys_script_from_site(site=SITE)

    original = text
    rail = contents_rail(page_id=PAGE_ID, href_for=lambda href: nav_href_from_site(SITE, href))
    text = EXISTING_RAIL.sub("", text)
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

    text = text.replace(chrome, chrome + "\n" + rail, 1)
    text = EXISTING_CHAPTER_META.sub("", text)
    text = EXISTING_CHAPTER_NAV.sub("", text)

    # Chapter marker sits at the top of main content.
    if re.search(r"<main\b[^>]*>", text, flags=re.I):
        text, n = re.subn(
            r"(<main\b[^>]*>)",
            r"\1\n" + meta,
            text,
            count=1,
            flags=re.I,
        )
        if n != 1:
            raise SystemExit(f"could not place chapter meta in {path}")
    else:
        text = text.replace(chrome, chrome + "\n" + meta, 1)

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
    path = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/ops.html")
    if not path.is_file():
        raise SystemExit(f"missing {path}")
    changed = inject(path)
    print(f"{'injected' if changed else 'unchanged'} docs chrome in {path}")


if __name__ == "__main__":
    main()
