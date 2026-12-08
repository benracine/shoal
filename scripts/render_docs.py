"""Render the project's markdown docs into a small static HTML tree."""

from __future__ import annotations

import html
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Keep the published tree small and stable.
DOCS = [
    ("README.md", "index.html", "shoal"),
    ("ARCHITECTURE.md", "architecture.html", "Architecture"),
    ("ROADMAP.md", "roadmap.html", "Roadmap"),
    ("CONTRIBUTING.md", "contributing.html", "Contributing"),
    ("docs/research.md", "research.html", "Research notes"),
]

# Repo-relative markdown paths → Pages paths under docs/.
PUBLISHED = {src: dest for src, dest, _ in DOCS}
GITHUB = "https://github.com/benracine/shoal"
GITHUB_TREE = f"{GITHUB}/tree/main"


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
        return f"{GITHUB_TREE}/{key}{anchor}"
    if key.startswith("requirements"):
        return f"../requirements/{anchor}"
    if key.endswith(".md"):
        # Unpublished markdown: send readers to GitHub rather than a 404.
        return f"{GITHUB}/blob/main/{key}{anchor}"
    return href


def render_markdown(text: str, src: str) -> str:
    """Tiny markdown subset: headings, lists, paragraphs, code, links, HTML."""
    lines = text.splitlines()
    out: list[str] = []
    in_code = False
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
        if line.startswith("```"):
            flush_paragraph()
            flush_list()
            if in_code:
                out.append("</code></pre>")
                in_code = False
            else:
                out.append("<pre><code>")
                in_code = True
            continue
        if in_code:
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
        out.append("</code></pre>")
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


def page(title: str, body: str, nav: str) -> str:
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
    ul {{ padding-left: 1.2rem; }}
    blockquote {{ margin: 0.8rem 0; padding-left: 1rem; border-left: 3px solid var(--line); color: var(--muted); }}
    img {{ max-width: 100%; height: auto; }}
  </style>
</head>
<body>
  <nav>{nav}</nav>
  <main>
{body}
  </main>
</body>
</html>
"""


def main() -> None:
    out_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/docs")
    out_dir.mkdir(parents=True, exist_ok=True)
    nav_links = [
        '<a href="../">viewer</a>',
        '<a href="./">docs</a>',
        '<a href="../requirements/">requirements</a>',
        '<a href="https://github.com/benracine/shoal">code</a>',
    ]
    for src_name, dest_name, title in DOCS:
        src = ROOT / src_name
        body = render_markdown(src.read_text(), src_name)
        (out_dir / dest_name).write_text(page(title, body, " ".join(nav_links)))

    images = ROOT / "docs" / "images"
    if images.is_dir():
        dest_images = out_dir / "images"
        if dest_images.exists():
            shutil.rmtree(dest_images)
        shutil.copytree(images, dest_images)

    index_items = "\n".join(
        f'<li><a href="{dest}">{html.escape(title)}</a></li>'
        for _, dest, title in DOCS
    )
    (out_dir / "README.html").write_text(
        page(
            "Docs",
            f"<h1>Docs</h1><ul>{index_items}</ul>",
            " ".join(nav_links),
        )
    )
    print(f"wrote {len(DOCS)} docs under {out_dir}")


if __name__ == "__main__":
    main()
