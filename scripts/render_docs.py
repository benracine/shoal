"""Render the project's markdown docs into a small static HTML tree."""

from __future__ import annotations

import html
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Keep the published tree small and stable. README becomes overview.html;
# docs/index.html is a hiring-manager hub that points at the viewer first.
DOCS = [
    ("README.md", "overview.html", "Overview"),
    ("docs/architecture.md", "architecture.html", "Architecture"),
    ("docs/roadmap.md", "roadmap.html", "Roadmap"),
    ("CONTRIBUTING.md", "contributing.html", "Contributing"),
    ("docs/research.md", "research.html", "Research notes"),
    ("docs/scenario.md", "scenario.html", "Reference scenario"),
]

# Repo-relative markdown paths → Pages paths under docs/.
PUBLISHED = {src: dest for src, dest, _ in DOCS}
GITHUB = "https://github.com/benracine/shoal"
GITHUB_TREE = f"{GITHUB}/tree/main"
GITHUB_BLOB = f"{GITHUB}/blob/main"
MERMAID_CDN = (
    "https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs"
)

ADRS = [
    (
        "0001-crdt-merge-over-consensus.md",
        "Merge shared state as CRDTs instead of agreeing by consensus",
    ),
    (
        "0002-own-simulator-over-turmoil.md",
        "Write a discrete-event simulator instead of using turmoil",
    ),
    (
        "0003-value-per-byte-scheduling.md",
        "Choose frame contents by value per byte",
    ),
]


def publish_href(href: str, src: str) -> str:
    """Rewrite a markdown href so it resolves on the hosted docs tree."""
    if href.startswith(("http://", "https://", "mailto:", "#")):
        return href

    path, anchor = href, ""
    if "#" in href:
        path, frag = href.split("#", 1)
        anchor = f"#{frag}"

    if not path:
        return href

    # Image paths from the README live under docs/images/ in the repo.
    if path.startswith("docs/images/"):
        return f"images/{path.removeprefix('docs/images/')}{anchor}"
    if path.startswith("images/"):
        return f"{path}{anchor}"

    # Resolve relative to the source file's directory.
    base = (ROOT / src).parent
    try:
        resolved = (base / path).resolve().relative_to(ROOT.resolve())
    except ValueError:
        return href
    key = resolved.as_posix()

    if key in PUBLISHED:
        return f"{PUBLISHED[key]}{anchor}"
    if key == "docs/adr" or key.startswith("docs/adr/"):
        return f"adr/{anchor}" if key == "docs/adr" else f"{GITHUB_BLOB}/{key}{anchor}"
    if key == "requirements" or key.startswith("requirements/"):
        # Hosted StrictDoc lives at /requirements/; source stays on GitHub.
        if key == "requirements" or key.endswith("/"):
            return f"{GITHUB_TREE}/requirements{anchor}"
        return f"{GITHUB_BLOB}/{key}{anchor}"
    # Pages hoists site/* to the site root; published docs live one level down.
    if key.startswith("site/") and not key.startswith("site/dist/"):
        return f"../{key.removeprefix('site/')}{anchor}"
    if key.endswith(".md"):
        # Unpublished markdown: send readers to GitHub rather than a 404.
        return f"{GITHUB_BLOB}/{key}{anchor}"
    # Source files (crates, scripts) are not copied onto Pages.
    if (ROOT / key).is_file():
        return f"{GITHUB_BLOB}/{key}{anchor}"
    return href


def render_markdown(text: str, src: str) -> str:
    """Tiny markdown subset: headings, lists, paragraphs, code, mermaid, links."""
    lines = text.splitlines()
    out: list[str] = []
    in_code = False
    code_lang = ""
    in_list = False
    paragraph: list[str] = []

    def flush_paragraph() -> None:
        nonlocal paragraph
        if paragraph:
            body = " ".join(paragraph)
            out.append(f"<p>{inline(body, src)}</p>")
            paragraph = []

    def flush_list() -> None:
        nonlocal in_list
        if in_list:
            out.append("</ul>")
            in_list = False

    for raw in lines:
        line = raw.rstrip()
        fence = re.match(r"^```(\w*)\s*$", line)
        if fence:
            flush_paragraph()
            flush_list()
            if in_code:
                if code_lang == "mermaid":
                    out.append("</div>")
                else:
                    out.append("</code></pre>")
                in_code = False
                code_lang = ""
            else:
                code_lang = fence.group(1) or ""
                if code_lang == "mermaid":
                    out.append('<div class="mermaid">')
                else:
                    out.append("<pre><code>")
                in_code = True
            continue
        if in_code:
            if code_lang == "mermaid":
                out.append(html.escape(raw))
            else:
                out.append(html.escape(raw))
            continue
        if not line.strip():
            flush_paragraph()
            flush_list()
            continue
        # Pass through trusted HTML blocks from our own markdown (README images).
        if line.lstrip().startswith("<"):
            flush_paragraph()
            flush_list()
            out.append(rewrite_html(line, src))
            continue
        heading = re.match(r"^(#{1,4})\s+(.*)$", line)
        if heading:
            flush_paragraph()
            flush_list()
            level = len(heading.group(1))
            out.append(f"<h{level}>{inline(heading.group(2), src)}</h{level}>")
            continue
        if re.match(r"^[-*]\s+", line):
            flush_paragraph()
            if not in_list:
                out.append("<ul>")
                in_list = True
            item = re.sub(r"^[-*]\s+", "", line)
            out.append(f"<li>{inline(item, src)}</li>")
            continue
        if line.startswith("> "):
            flush_paragraph()
            flush_list()
            out.append(f"<blockquote><p>{inline(line[2:], src)}</p></blockquote>")
            continue
        paragraph.append(line.strip())

    flush_paragraph()
    flush_list()
    if in_code:
        out.append("</div>" if code_lang == "mermaid" else "</code></pre>")
    return "\n".join(out)


def rewrite_html(fragment: str, src: str) -> str:
    """Rewrite href/src attributes inside a trusted HTML fragment."""

    def repl(match: re.Match[str]) -> str:
        attr, quote, value = match.group(1), match.group(2), match.group(3)
        return f"{attr}={quote}{publish_href(value, src)}{quote}"

    return re.sub(
        r"""\b(href|src)=(["'])([^"']+)\2""",
        repl,
        fragment,
    )


def inline(text: str, src: str) -> str:
    text = html.escape(text)
    text = re.sub(r"`([^`]+)`", r"<code>\1</code>", text)

    def link(match: re.Match[str]) -> str:
        label, href = match.group(1), match.group(2)
        return f'<a href="{publish_href(href, src)}">{label}</a>'

    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<em>\1</em>", text)
    return text


def page(title: str, body: str, nav: str, *, mermaid: bool = False) -> str:
    mermaid_bits = ""
    if mermaid:
        mermaid_bits = f"""
  <script type="module">
    import mermaid from '{MERMAID_CDN}';
    mermaid.initialize({{ startOnLoad: true, theme: 'dark' }});
  </script>
"""
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{html.escape(title)} · shoal</title>
  <style>
    :root {{ color-scheme: dark; --bg:#08090c; --text:#e8edf4; --muted:#8b96a8; --line:#1c2230; --accent:#67e8f9; }}
    body {{ margin:0; font:16px/1.5 ui-sans-serif,system-ui,sans-serif; background:var(--bg); color:var(--text); }}
    main {{ max-width: 46rem; margin: 0 auto; padding: 1.5rem 1.25rem 3rem; }}
    nav {{ display:flex; flex-wrap:wrap; gap:0.75rem 1rem; padding:1rem 1.25rem; border-bottom:1px solid var(--line); }}
    nav a {{ color:var(--accent); text-decoration:none; }}
    a {{ color:var(--accent); }}
    h1,h2,h3,h4 {{ line-height:1.25; }}
    code, pre {{ font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }}
    pre {{ overflow:auto; padding:0.85rem 1rem; background:#0e1018; border:1px solid var(--line); }}
    .mermaid {{ margin: 1rem 0; padding: 0.75rem; background:#0e1018; border:1px solid var(--line); overflow:auto; }}
    ul {{ padding-left: 1.2rem; }}
    blockquote {{ margin: 0.8rem 0; padding-left: 1rem; border-left: 3px solid var(--line); color: var(--muted); }}
    img {{ max-width: 100%; height: auto; }}
    .lede {{ color: var(--muted); max-width: 40rem; }}
    .cta {{ display:inline-block; margin: 0.75rem 0.6rem 1.25rem 0; padding: 0.55rem 0.9rem; border:1px solid var(--accent); color:var(--bg); background:var(--accent); text-decoration:none; font-weight:600; }}
    .cta:hover {{ filter: brightness(1.05); }}
    .cta-secondary {{ color: var(--accent); background: transparent; }}
    .meta {{ color: var(--muted); font-size: 0.92rem; }}
    table {{ border-collapse: collapse; width: 100%; margin: 0.75rem 0 1.25rem; font-size: 0.95rem; }}
    th, td {{ border: 1px solid var(--line); padding: 0.45rem 0.6rem; text-align: left; vertical-align: top; }}
    th {{ color: var(--muted); font-weight: 600; }}
  </style>
</head>
<body>
  <nav>{nav}</nav>
  <main>
{body}
  </main>{mermaid_bits}
</body>
</html>
"""


def hub_body() -> str:
    links = "\n".join(
        f'  <li><a href="{dest}">{html.escape(title)}</a></li>'
        for _, dest, title in DOCS
    )
    return f"""<h1>Docs</h1>
<p class="lede">New here? Skim <a href="overview.html">the overview</a> (the pitch hiring managers see on GitHub), then open the viewer. The <a href="scenario.html">reference scenario</a> has the fleet mix, channel timing, and packing strategies.</p>
<p><a class="cta" href="../">Open the viewer</a>
<a class="cta cta-secondary" href="overview.html">How it works</a></p>
<ul>
{links}
  <li><a href="adr/">Decision records</a> <span class="meta">(drafts)</span></li>
  <li><a href="../requirements/">Requirements</a></li>
</ul>
"""


def adr_index_body() -> str:
    items = "\n".join(
        f'  <li><a href="{GITHUB_BLOB}/docs/adr/{name}">{html.escape(title)}</a>'
        f' <span class="meta">draft</span></li>'
        for name, title in ADRS
    )
    return f"""<h1>Decision records</h1>
<p class="lede">Why CRDTs, why a custom simulator, why value per byte. Drafts live in the repo until the author fills them; open a file on GitHub to read the template and status.</p>
<ul>
{items}
</ul>
<p class="meta"><a href="../">Back to docs</a></p>
"""


def main() -> None:
    out_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/docs")
    out_dir.mkdir(parents=True, exist_ok=True)
    nav_links = [
        '<a href="../">viewer</a>',
        '<a href="./">docs</a>',
        '<a href="../requirements/">requirements</a>',
        f'<a href="{GITHUB}">code</a>',
    ]
    nav = " ".join(nav_links)

    for src_name, dest_name, title in DOCS:
        src = ROOT / src_name
        body = render_markdown(src.read_text(), src_name)
        needs_mermaid = 'class="mermaid"' in body
        (out_dir / dest_name).write_text(
            page(title, body, nav, mermaid=needs_mermaid)
        )

    images = ROOT / "docs" / "images"
    if images.is_dir():
        dest_images = out_dir / "images"
        if dest_images.exists():
            shutil.rmtree(dest_images)
        shutil.copytree(images, dest_images)

    (out_dir / "index.html").write_text(page("Docs", hub_body(), nav))

    adr_dir = out_dir / "adr"
    adr_dir.mkdir(parents=True, exist_ok=True)
    (adr_dir / "index.html").write_text(
        page(
            "Decision records",
            adr_index_body(),
            " ".join(
                [
                    '<a href="../../">viewer</a>',
                    '<a href="../">docs</a>',
                    '<a href="../../requirements/">requirements</a>',
                    f'<a href="{GITHUB}">code</a>',
                ]
            ),
        )
    )
    print(f"wrote {len(DOCS)} docs + hub + adr index under {out_dir}")


if __name__ == "__main__":
    main()
