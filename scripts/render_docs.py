"""Render the project's markdown docs into a small static HTML tree."""

from __future__ import annotations

import html
import os
from hashlib import sha256
import re
import shutil
import subprocess
import tempfile
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Keep the published tree small and stable. docs/overview.md is the hosted
# overview (prose); root README.md keeps the GitHub media chain.
# docs/README.md becomes the hosted hub (index.html) in reading-path order.
DOCS = [
    ("docs/walkthrough.md", "walkthrough.html", "Shoal in five minutes"),
    ("docs/principles.md", "principles.html", "Principles"),
    ("docs/overview.md", "overview.html", "Overview"),
    ("docs/scenario.md", "scenario.html", "Scenario"),
    ("docs/reconnect.md", "reconnect.html", "When the fleet reconnects"),
    ("docs/navigation-drift.md", "navigation-drift.html", "Navigation drift"),
    ("docs/passive-plume.md", "passive-plume.html", "When the plume source moves"),
    ("docs/architecture.md", "architecture.html", "Architecture"),
    ("docs/research.md", "research.html", "Research"),
    ("docs/glossary.md", "glossary.html", "Glossary"),
    ("docs/subject-index.md", "subject-index.html", "Subject index"),
    ("docs/roadmap.md", "roadmap.html", "Roadmap"),
    ("CONTRIBUTING.md", "contributing.html", "Contributing"),
]
HUB_SRC = "docs/README.md"

# Repo-relative markdown paths → Pages paths under docs/.
PUBLISHED = {src: dest for src, dest, _ in DOCS}
GITHUB = "https://github.com/benracine/shoal"
GITHUB_TREE = f"{GITHUB}/tree/main"
GITHUB_BLOB = f"{GITHUB}/blob/main"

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
    query = ""
    if "?" in path:
        path, args = path.split("?", 1)
        query = f"?{args}"
    anchor = f"{query}{anchor}"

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
    if key in ("docs/README.md", "docs"):
        return f"./{anchor}"
    if key == "docs/adr" or key.startswith("docs/adr/"):
        return f"adr/{anchor}" if key == "docs/adr" else f"{GITHUB_BLOB}/{key}{anchor}"
    if key == "requirements" or key.startswith("requirements/"):
        # Hosted StrictDoc lives at /requirements/; source tree stays on GitHub.
        if key == "requirements" or key.endswith("/"):
            return f"../requirements/{anchor}"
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


# In-docs strip follows the hub reading path.
# The contents page, sidebar, mobile disclosure, and reading sequence share this list.
START_HERE = (
    ("walkthrough", "Shoal in five minutes", "walkthrough.html", "Watch two recorded results and try a local run."),
)
CHAPTERS = (
    ("overview", "Overview", "overview.html", "The problem and what the simulation found."),
    ("scenario", "Scenario", "scenario.html", "The simulated ocean, fleet, and acoustic link."),
    ("results", "Results", "../ops.html", "How the message-packing rules compared across 100 seeds."),
    ("architecture", "Architecture", "architecture.html", "How a measurement moves through the Rust code."),
    ("reconnect", "When the fleet reconnects", "reconnect.html", "What changes when contact returns after a blackout."),
    ("navigation-drift", "Navigation drift", "navigation-drift.html", "What happens when readings have the wrong positions."),
    ("passive-plume", "When the plume source moves", "passive-plume.html", "What stays in the water after the source moves."),
)
REFERENCE = (
    ("glossary", "Glossary", "glossary.html", ""),
    ("subject-index", "Subject index", "subject-index.html", ""),
    ("principles", "Principles", "principles.html", ""),
    ("requirements", "Requirements", "../requirements/", ""),
    ("research", "Research", "research.html", ""),
    ("adr", "Decisions", "adr/", ""),
    ("roadmap", "Roadmap", "roadmap.html", ""),
    ("contributing", "Contributing", "contributing.html", ""),
)
CONTENTS = (("Start here", START_HERE), ("Chapters", CHAPTERS), ("Reference", REFERENCE))


def contents_list(*, page_id: str, href_for, landing: bool = False) -> str:
    """Give each presentation the same ordering, labels, links, and current page."""
    parts = []
    if not landing:
        parts.append(f'<a class="contents-home" href="{href_for("index.html")}">All contents</a>')
    for title, entries in CONTENTS:
        tag = "ol" if title == "Chapters" else "ul"
        slug = title.lower().replace(" ", "-")
        anchor = f' id="{slug}"' if landing else ""
        heading = "h2" if landing else "p"
        parts.append(f'<{heading} class="contents-heading"{anchor}>{title}</{heading}>')
        parts.append(f'<{tag} class="contents-links">')
        for key, label, href, description in entries:
            current = ' aria-current="page"' if key == page_id else ""
            description = f'<p>{html.escape(description)}</p>' if landing and description else ""
            parts.append(f'<li><a href="{href_for(href)}"{current}>{html.escape(label)}</a>{description}</li>')
        parts.append(f'</{tag}>')
    return "\n".join(parts)


def contents_rail(*, page_id: str, href_for) -> str:
    return f'<aside class="contents-rail"><nav aria-label="Contents">{contents_list(page_id=page_id, href_for=href_for)}</nav></aside>'


def nav_href(*, depth: int, href: str) -> str:
    """Resolve a documentation href for a page under docs/ (depth levels below site root)."""
    if href.startswith(("http://", "https://")):
        return href
    if href.startswith("../"):
        return ("../" * (depth - 1)) + href if depth > 1 else href
    prefix = "" if depth == 1 else "../"
    return f"{prefix}{href}"


def nav_href_from_site(site: str, href: str) -> str:
    """Resolve a documentation href given a prefix to the site root (e.g. '../')."""
    if href.startswith(("http://", "https://")):
        return href
    if href.startswith("../"):
        return f"{site}{href[3:]}"
    return f"{site}docs/{href}"


SITE_VIEWS = (
    ("docs", "Docs", "docs/"),
    ("rustdoc", "Rust API", "rustdoc/"),
    ("results", "Results", ""),
)
RENDERER_VIEWS = (
    ("viewer", "Rerun", ""),
    ("replay", "JavaScript", "reconnect-viewer.html"),
    ("bevy", "Bevy", "bevy-replay.html"),
)
RESULT_PAGES = {key for key, _, _ in RENDERER_VIEWS}


def docs_chrome(*, page_id: str, root: str, href_for, show_picker: bool = True) -> str:
    """Render one site nav; show the chapter picker only within Docs."""
    section = "results" if page_id in RESULT_PAGES else "rustdoc" if page_id == "rustdoc" else "docs"
    views = []
    for key, label, href in SITE_VIEWS:
        current = ""
        if key == section:
            at_root = page_id in ("index", "rustdoc", "viewer")
            mode = "page" if at_root else "location"
            current = f' aria-current="{mode}"'
        views.append(f'<a href="{root}{href}"{current}>{label}</a>')

    picker = ""
    if show_picker and section == "docs" and page_id != "index":
        picker_class = "contents-picker is-reference" if page_id == "requirements" else "contents-picker"
        picker = f"""<details class="{picker_class}">
    <summary>Contents</summary>
    <nav class="contents-panel" aria-label="Contents">{contents_list(page_id=page_id, href_for=href_for)}</nav>
  </details>"""
    return f"""<header class="bar docs-chrome">
  <div class="brand"><a class="name" href="{root}">Shoal</a></div>
  <nav class="view-tabs" aria-label="Shoal views" data-section="{section}">
    {" ".join(views)}
  </nav>
  {picker}
  <a class="project-link" href="{GITHUB}">GitHub</a>
</header>"""


def renderer_tabs(markup: str, *, active: str, bevy: bool) -> str:
    """Place both direct renderer links in the same location on each view."""
    marker = "<!-- RENDERER_TABS -->"
    if markup.count(marker) != 1:
        raise ValueError("expected one renderer tabs marker")
    links = []
    for _, name, route in RENDERER_VIEWS if bevy else RENDERER_VIEWS[:-1]:
        current = ' aria-current="page"' if name == active else ""
        links.append(f'<a href="./{route}"{current}>{name}</a>')
    return markup.replace(
        marker,
        '<nav class="renderer-tabs section-switcher" aria-label="Replay renderers">'
        '<span class="section-switcher-title" aria-hidden="true">Viewers</span>'
        f'{" ".join(links)}</nav>',
    )


def insert_site_header(template: str, *, site: str, page_id: str, bevy: bool = False) -> str:
    marker = "<!-- SHARED_SITE_HEADER -->"
    if template.count(marker) != 1:
        raise ValueError("expected one shared header marker")
    chrome = docs_chrome_from_site(site=site, page_id=page_id)
    return template.replace(marker, chrome).replace("<!-- SHARED_SITE_PAGER -->", site_pager(site, page_id, bevy=bevy))


API_CRATES = ("shoal_environment", "shoal_protocol", "shoal_sim", "shoal_vehicle")


def crate_links(*, prefix: str, current: str = "") -> str:
    """Links to alphabetized crate roots; native Rustdoc owns the item links."""
    links = []
    for crate in API_CRATES:
        marker = ' aria-current="location"' if crate == current else ""
        links.append(f'<a href="{prefix}{crate}/"{marker}>{crate.replace("_", "-")}</a>')
    return "".join(links)


def add_rustdoc_navigation(root: Path) -> None:
    """Give generated pages a way back without changing Rustdoc's search or layout."""
    content = re.compile(r'<section id="main-content"[^>]*>')
    # Insert beside the native crate header, not inside Rustdoc's dynamic item list.
    sidebar = '<div class="sidebar-elems">'
    for page_path in sorted(root.rglob("*.html")):
        if page_path == root / "index.html":
            continue
        source = page_path.read_text()
        depth = len(page_path.relative_to(root).parts) - 1
        back = "../" * depth or "./"
        trail = (
            '<p class="shoal-api-links"><a href="' + back + '">Rust API</a>'
            ' · <a href="' + back + '../docs/">Shoal Docs</a></p>'
        )
        updated = content.sub(lambda match: match[0] + trail, source, count=1)
        if sidebar in updated and updated != source:
            current = next((part for part in page_path.relative_to(root).parts if part in API_CRATES), "")
            links = crate_links(prefix=back, current=current)
            switcher = (
                '<details class="shoal-crates"><summary>Crates</summary>'
                '<div style="display:grid;gap:.25rem;padding:.35rem 0">'
                f'{links}</div></details>'
            )
            updated = updated.replace(sidebar, sidebar + switcher, 1)
        if updated != source:
            page_path.write_text(updated)
    landing = ROOT / "site" / "rustdoc-index.html"
    (root / "index.html").write_text(
        insert_site_header(landing.read_text(), site="../", page_id="rustdoc").replace(
            "<!-- CRATE_RAIL -->",
            '<nav class="section-switcher crate-rail" aria-label="Rust crates">'
            '<span class="section-switcher-title" aria-hidden="true">Crates</span>'
            f'{crate_links(prefix="./")}</nav>',
        )
    )


def docs_chrome_from_docs(*, depth: int, page_id: str) -> str:
    """Chrome for a page living under docs/ (or adr/)."""
    return docs_chrome(
        page_id=page_id,
        root="../" * depth,
        href_for=lambda href: nav_href(depth=depth, href=href),
    )


def docs_chrome_from_site(*, site: str, page_id: str) -> str:
    """Chrome for a page outside docs/ (Results, Requirements) given site-root prefix."""
    return docs_chrome(
        page_id=page_id,
        root=site,
        href_for=lambda href: nav_href_from_site(site, href),
    )


def chapter_index(page_id: str) -> int | None:
    keys = [key for key, _, _, _ in CHAPTERS]
    try:
        return keys.index(page_id)
    except ValueError:
        return None


def chapter_meta(*, page_id: str) -> str:
    """Quiet 'you are here' marker above the chapter title."""
    i = chapter_index(page_id)
    if i is None:
        return ""
    n = len(CHAPTERS)
    return (
        f'<p class="chapter-meta">Chapter {i + 1} of {n}</p>'
    )


def chapter_pager(*, page_id: str, href_for, root: str) -> str:
    """Prev/next steps through numbered chapters; references have no pager."""
    i = chapter_index(page_id)
    if i is None and page_id != "index":
        return ""
    if i is None:
        return turn_links(next_href=href_for(CHAPTERS[0][2]), next_label=CHAPTERS[0][1])
    if i > 0:
        _, prev_label, prev_href, _ = CHAPTERS[i - 1]
    else:
        prev_label, prev_href = "Contents", "index.html"
    if i + 1 < len(CHAPTERS):
        _, next_label, next_href, _ = CHAPTERS[i + 1]
        return turn_links(href_for(prev_href), prev_label, href_for(next_href), next_label)
    return turn_links(href_for(prev_href), prev_label, root + "rustdoc/", "Rust API")


def site_pager(site: str, page_id: str, *, bevy: bool) -> str:
    """Join the non-chapter destinations to the reading order."""
    renderers = RENDERER_VIEWS if bevy or page_id == "bevy" else RENDERER_VIEWS[:-1]
    api = ("rustdoc", "Rust API", "rustdoc/")
    order = (api, *renderers)
    position = next((i for i, (key, _, _) in enumerate(order) if key == page_id), None)
    if position is None:
        return ""
    if position == 0:
        _, previous_label, href, _ = CHAPTERS[-1]
        previous_href = nav_href_from_site(site, href)
    else:
        _, previous_label, href = order[position - 1]
        previous_href = site + href
    if position + 1 == len(order):
        return turn_links(previous_href, previous_label)
    _, next_label, href = order[position + 1]
    return turn_links(previous_href, previous_label, site + href, next_label)


def turn_links(prev_href: str = "", prev_label: str = "", next_href: str = "", next_label: str = "") -> str:
    prev_html = (
        f'<a class="chapter-prev" href="{prev_href}">'
        f'<span class="chapter-dir">Previous</span>'
        f'<span class="chapter-title">{html.escape(prev_label)}</span></a>'
    ) if prev_href else '<span class="chapter-slot"></span>'
    next_html = '<span class="chapter-slot"></span>'
    if next_href:
        next_html = (
            f'<a class="chapter-next" href="{next_href}">'
            f'<span class="chapter-dir">Next</span>'
            f'<span class="chapter-title">{html.escape(next_label)}</span></a>'
        )
    return f"""<nav class="chapter-nav" aria-label="Chapter">
  {prev_html}
  {next_html}
</nav>"""


def chapter_pager_from_docs(*, depth: int, page_id: str) -> str:
    return chapter_pager(
        page_id=page_id,
        href_for=lambda href: nav_href(depth=depth, href=href),
        root="../" * depth,
    )


def chapter_pager_from_site(*, site: str, page_id: str) -> str:
    return chapter_pager(
        page_id=page_id,
        href_for=lambda href: nav_href_from_site(site, href),
        root=site,
    )


def docs_keys_script(src: str) -> str:
    """Load ArrowLeft/ArrowRight handler that follows chapter-prev/next hrefs."""
    return f'<script src="{src}" defer></script>'


def docs_keys_script_from_docs(*, depth: int) -> str:
    return docs_keys_script(f"{'../' * depth}docs-keys.js")


def docs_keys_script_from_site(*, site: str) -> str:
    return docs_keys_script(f"{site}docs-keys.js")


def hub_body() -> str:
    """Render docs/README.md as the hosted hub body (chrome owns navigation)."""
    src = HUB_SRC
    md = (ROOT / src).read_text()
    # Drop the H1; the page chrome already titles the hub.
    md = re.sub(r"^# .+\n+", "", md, count=1)
    lede = re.split(r"\n\s*\n", md.strip(), maxsplit=1)[0]
    listing = contents_list(page_id="index", href_for=lambda href: href, landing=True)
    return f"""<h1 id="hub">Contents</h1>
<p class="lede">{html.escape(lede)}</p>
<p class="reading-hint">Use the sidebar to browse or the search button to find a topic. Press <kbd>←</kbd> and <kbd>→</kbd> to move between chapters.</p>
<nav class="contents-index" aria-label="Contents">
{listing}
</nav>
"""



def adr_index_body() -> str:
    items = "\n".join(
        f'  <li><a href="{GITHUB_BLOB}/docs/adr/{name}">{html.escape(title)}</a>'
        f' <span class="meta">draft</span></li>'
        for name, title in ADRS
    )
    return f"""<h1 id="decisions">Decisions</h1>
<p class="lede">Why CRDT merge, why a custom simulator, why value per byte. Drafts live in the repo until the author fills them; open a file on GitHub for the template and status.</p>
<ul>
{items}
</ul>
"""


def linked_docs_images() -> set[str]:
    """Basenames still referenced from published docs markdown (not the README media chain)."""
    names: set[str] = set()
    patterns = (
        re.compile(r"""(?:src|href)=(["'])(?:\./)?images/([^"']+)\1"""),
        re.compile(r"""!\[[^\]]*\]\((?:\./)?images/([^)]+)\)"""),
    )
    for src_name, _, _ in DOCS:
        text = (ROOT / src_name).read_text()
        for pat in patterns:
            for match in pat.finditer(text):
                names.add(match.group(match.lastindex or 1))
    return names


def main() -> None:
    out_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "site/dist/docs")
    out_dir.mkdir(parents=True, exist_ok=True)
    bevy = bool(os.environ.get("SHOAL_BEVY_WEB_DIR"))
    for filename, page_id in zip(sys.argv[2:4], ("viewer", "replay"), strict=False):
        viewer = Path(filename)
        viewer.write_text(insert_site_header(viewer.read_text(), site="./", page_id=page_id, bevy=bevy))
    if len(sys.argv) > 4:
        add_rustdoc_navigation(Path(sys.argv[4]))

    # Docs and their injected siblings share one navigation stylesheet.
    site_root = out_dir.parent
    for name in ("style.css", "docs.css", "navigation.css", "docs-keys.js", "docs-copy.js"):
        src_asset = ROOT / "site" / name
        if src_asset.is_file():
            shutil.copy2(src_asset, site_root / name)

    build_book(out_dir)


def book_source(markdown: str, source: str) -> str:
    """Keep repository markdown untouched; resolve links at the hosting boundary."""
    chunks = re.split(r"(^```.*?^```[^\S\n]*$)", markdown, flags=re.M | re.S)
    for index, text in enumerate(chunks):
        if index % 2:
            if text.startswith("```mermaid\n"):
                definition = text.removeprefix("```mermaid\n").removesuffix("```")
                digest = sha256(definition.encode()).hexdigest()
                image = ROOT / "docs/images/shoal-sequence.svg"
                if f'data-source-sha256="{digest}"' not in image.read_text():
                    raise SystemExit("Regenerate docs/images/shoal-sequence.svg from the Mermaid source")
                chunks[index] = ("![Successful acoustic frame: send, receive, validate and merge,"
                                 " then update the estimate on the next tick](images/shoal-sequence.svg)")
            continue
        text = re.sub(r"(\[[^\]\n]+\]\()([^ )\n]+)(\))",
                      lambda match: match[1] + publish_href(match[2], source) + match[3], text)
        text = rewrite_html(text, source)
        # Match the old published slugs, including punctuation in numbered headings.
        chunks[index] = re.sub(r"^(#{1,4} )(.+)$", lambda m: m[0] + " {#" +
                               re.sub(r"[^a-z0-9]+", "-", m[2].lower()).strip("-") + "}",
                               text, flags=re.M)
    return "".join(chunks)


def prep_chapter(markdown: str, name: str, site_root: Path) -> str:
    if name == "walkthrough.html" and (site_root / "navigation-drift.svg").is_file():
        evidence = ('<figure><img src="../navigation-drift.svg" alt="Final plume estimates and the true center.">'
                    '</figure>\n\n<a href="../navigation-drift.rrd" download>Download the Rerun recording</a>'
                    ' · <a href="../navigation-drift-samples.csv" download>Download the samples</a>')
        markdown = markdown.replace("## 2. Does it matter", evidence + "\n\n## 2. Does it matter", 1)
    if name == "passive-plume.html" and (site_root / "passive-plume.rrd").is_file():
        media = ('<a href="../passive-plume.rrd" download>Download the Rerun recording</a>'
                 ' · <a href="../passive-plume-probes.csv" download>Download the probe CSV</a>')
        markdown = markdown.replace("## Run it", media + "\n\n## Run it", 1)
    return markdown


def book_summary() -> str:
    """Feed the existing group/order to mdBook's native navigation."""
    summary = ["# Summary", "", "[Contents](contents.md)"]
    for group, entries in CONTENTS:
        summary.extend(("", f"# {group}", "") if group == "Chapters" else ("", "---", "") if group == "Reference" else ("",))
        for key, label, path, _ in entries:
            if key == "requirements":
                continue  # StrictDoc remains linked from the book landing and its prose.
            path = {"results": "results.html", "adr": "adr/index.html"}.get(key, path)
            bullet = "- " if group == "Chapters" else ""
            summary.append(f"{bullet}[{label}]({Path(path).with_suffix('.md')})")
    return "\n".join(summary) + "\n"


def build_book(out_dir: Path) -> None:
    expected = "mdbook v0.5.2"
    if not shutil.which("mdbook"):
        raise SystemExit(f"Docs require {expected}; install it and add it to PATH")
    version = subprocess.check_output(["mdbook", "--version"], text=True).strip()
    if version != expected:
        raise SystemExit(f"Docs require {expected}; found {version}")
    with tempfile.TemporaryDirectory(prefix="shoal-book-") as staging:
        book = Path(staging)
        shutil.copy2(ROOT / "book/book.toml", book)
        source_dir = book / "src"
        source_dir.mkdir()
        theme = book / "theme"
        theme.mkdir()
        header = docs_chrome(page_id="index", root="{{path_to_root}}../",
                             href_for=lambda href: href, show_picker=False)
        (theme / "header.hbs").write_text(header)
        (theme / "head.hbs").write_text(
            '<link rel="stylesheet" href="{{path_to_root}}../navigation.css">\n'
            '<script src="{{path_to_root}}../docs-keys.js" defer></script>\n')
        palette = (ROOT / "site/style.css").read_text().split("\n}", 1)[0] + "\n}\n"
        # mdBook owns --bg; use a separate Shoal token for the adapter.
        palette = palette.replace("--bg:", "--shoal-book-bg:").replace("var(--bg)", "var(--shoal-book-bg)")
        (book / "shoal-book.css").write_text(palette + (ROOT / "book/shoal-book.css").read_text())
        (source_dir / "SUMMARY.md").write_text(book_summary())
        (source_dir / "contents.md").write_text(hub_body().replace('href="../ops.html"', 'href="results.html"'))
        (source_dir / "results.md").write_text(
            "# Results\n\nCompare the packing rules across 100 seeds. The Results board has the chart, "
            "the measurement definitions, and what the experiment leaves open.\n\n"
            "[Open the Results chart](../ops.html).\n")
        (source_dir / "adr").mkdir()
        (source_dir / "adr/index.md").write_text(adr_index_body())
        for name, dest, _ in DOCS:
            chapter = book_source((ROOT / name).read_text(), name)
            (source_dir / Path(dest).with_suffix(".md")).write_text(
                prep_chapter(chapter, dest, out_dir.parent))
        images = source_dir / "images"
        images.mkdir()
        for name in sorted(linked_docs_images() | {"shoal-sequence.svg"}):
            shutil.copy2(ROOT / "docs/images" / name, images / name)
        subprocess.run(["mdbook", "build", str(book), "--dest-dir", str(out_dir.resolve())], check=True)
        connect_reading_path(out_dir)


def connect_reading_path(out_dir: Path) -> None:
    """Keep mdBook's own two arrow controls and keyboard handler on the site route."""
    for route, relation, destination in (
        ("index.html", "next prefetch", "overview.html"),
        ("contents.html", "next prefetch", "overview.html"),
        ("overview.html", "prev", "index.html"),
        ("passive-plume.html", "next prefetch", "../rustdoc/"),
    ):
        path = out_dir / route
        markup, count = re.subn(
            rf'(<a rel="{relation}" href=")[^"]+(" class="(?:mobile-)?nav-chapters )',
            lambda m: m[1] + destination + m[2], path.read_text())
        if count != 2:
            raise ValueError(f"{route}: expected native desktop and mobile chapter controls")
        path.write_text(markup)


if __name__ == "__main__":
    main()
