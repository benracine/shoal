"""Give the standalone packing-rule chart the shared Docs chrome."""

from __future__ import annotations

import re
import sys
from pathlib import Path

# Allow `python3 scripts/inject_ops_chrome.py` without installing a package.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from render_docs import (  # noqa: E402
    contents_rail,
    docs_chrome_from_site,
    nav_href_from_site,
)

PAGE_ID = "packing-chart"
SITE = "./"

EXISTING_CHROME = re.compile(
    r'<header class="bar(?:\s+docs-chrome)?">.*?</header>\s*',
    flags=re.S,
)
EXISTING_RAIL = re.compile(r'<aside class="contents-rail">.*?</aside>\s*', flags=re.S)


def inject(path: Path) -> bool:
    text = path.read_text()
    chrome = docs_chrome_from_site(site=SITE, page_id=PAGE_ID)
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
