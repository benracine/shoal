"""Inspection checks for the hosted story site (R2.3).

Verifies that the curated recording is wired to the Rerun viewer version that
matches the SDK pin in Cargo.toml / justfile / site package.json. Run against
the source tree always; pass a built dist directory to also check the artifact.

@relation(R2.3, scope=file)
"""

from __future__ import annotations

import hashlib
import json
import math
import re
import subprocess
from statistics import median
import sys
from pathlib import Path
from urllib.parse import urljoin, urlsplit

ROOT = Path(__file__).resolve().parent.parent
PIN = "0.45.0"


def check_test_source_links(trace: str) -> None:
    """Cross-check built source anchors against named witnesses in the checkout."""
    from render_docs import GITHUB_REF

    source = ROOT / "docs/whale-watch-verification.md"
    expected = [
        ((source.parent / path).resolve().relative_to(ROOT).as_posix(), name)
        for path, name in re.findall(r"\]\(([^)]+[.]rs)#test-(\w+)\)", source.read_text())
    ]
    actual = re.findall(
        r'href="https://github[.]com/benracine/shoal/blob/([^/]+)/'
        r'(crates/shoal-sim/examples/whale_watch[^"#]*[.]rs)#L([0-9]+)"',
        trace,
    )
    assert len(expected) == len(actual) == 7, "expected all seven named witness links"
    for (path, name), (revision, linked_path, line) in zip(expected, actual, strict=True):
        assert revision == GITHUB_REF and linked_path == path, name
        declaration = (ROOT / path).read_text().splitlines()[int(line) - 1].strip()
        assert re.match(rf"fn {re.escape(name)}\s*\(", declaration), (name, declaration)


def pinned_sdk_version() -> str:
    cargo = (ROOT / "Cargo.toml").read_text()
    m = re.search(r'^rerun\s*=\s*\{\s*version\s*=\s*"([^"]+)"', cargo, re.M)
    if not m:
        raise AssertionError("Cargo.toml does not pin rerun")
    just = (ROOT / "justfile").read_text()
    jm = re.search(r'^rerun_version\s*:=\s*"([^"]+)"', just, re.M)
    if not jm:
        raise AssertionError("justfile does not pin rerun_version")
    if m.group(1) != jm.group(1):
        raise AssertionError(
            f"rerun pin mismatch: Cargo {m.group(1)} vs just {jm.group(1)}"
        )
    return m.group(1)


# @relation(R2.3, scope=file)
# @relation(R2.3, scope=function)
def test_site_source_pins_matching_viewer() -> None:
    """Source of the published site names the SDK-matching viewer."""
    sdk = pinned_sdk_version()
    assert sdk == PIN, f"unexpected SDK pin {sdk}"

    pkg = json.loads((ROOT / "site" / "package.json").read_text())
    dep = pkg.get("dependencies", {}).get("@rerun-io/web-viewer")
    assert dep == sdk, f"site package pins {dep!r}, want {sdk!r}"

    html = (ROOT / "site" / "index.html").read_text()
    assert f'content="{sdk}"' in html, "index.html missing shoal-rerun-version meta"
    assert f'data-rerun-version="{sdk}"' in html, "index.html missing recording pin"
    assert 'href="./shoal.rrd"' in html, "index.html does not link the reference recording"
    assert 'href="./?replay=reference"' in html, "index.html does not open the reference recording"
    assert 'data-rrd="./reconnect-paired.rrd"' in html, "paired recording must be the default"
    check_replay_fallback(html)
    for seconds in (0, 1200, 2400):
        assert f'data-seconds="{seconds}"' in html, f"missing replay jump at {seconds}s"

    main_js = (ROOT / "site" / "main.js").read_text()
    assert "@rerun-io/web-viewer" in main_js or "web-viewer/index.js" in main_js
    assert f'"{sdk}"' in main_js, "viewer embed does not assert the pinned version"

    keys_js = (ROOT / "site" / "docs-keys.js").read_text()
    assert "ArrowLeft" in keys_js and "ArrowRight" in keys_js, (
        "docs-keys.js must handle Left/Right arrows"
    )
    assert "chapter-prev" in keys_js and "chapter-next" in keys_js, (
        "docs-keys.js must follow chapter page-turn hrefs, not a second order"
    )
    assert "#viewer" in keys_js and "CANVAS" in keys_js, (
        "docs-keys.js must not steal arrows from the Rerun host or canvas"
    )

    assert '<!-- SHARED_SITE_PAGER -->' in html, "Replay must join the generated reading sequence"
    assert 'src="./docs-keys.js"' in html, (
        "viewer must load chapter arrow-key navigation"
    )


def check_replay_fallback(html: str) -> None:
    """The review path works before the interactive viewer opens."""
    intro, replay = html.split('<details id="interactive-replay">', 1)
    assert 'href="./requirements/"' not in intro, "Requirements belongs in Docs"
    for link in ("ops.html", "shoal-rerun.gif", "shoal.rrd", "reconnect-paired.rrd"):
        assert f'href="./{link}"' in intro, f"missing static replay fallback: {link}"
    primary = re.search(r'<nav class="replay-start"[^>]*>(.*?)</nav>', intro, re.S)
    assert primary and primary[1].count("<a ") == 3
    assert 'href="./docs/reconnect.html#first-result">Why recovery takes time' in primary[1]
    assert 'class="watch-comparison" href="./reconnect-viewer.html?t=2400">Watch the comparison' in intro
    assert re.search(r'src="\./reconnect-40m(?:-[0-9a-f]{16})?\.webp"', intro)
    assert 'href="./docs/walkthrough.html"' in primary[1]
    recordings = re.search(r'<details class="recording-links">(.*?)</details>', intro, re.S)
    assert recordings and "<summary>Recordings and downloads</summary>" in recordings[1]
    assert 'href="./reconnect-paired-legacy.rrd" download' in recordings[1], (
        "the original dive replay belongs in Recordings and downloads"
    )
    assert "Open the paired replay in Rerun</summary>" in replay
    assert "<noscript>" in replay



def test_landing_scores_are_from_the_replay() -> None:
    """Keep the static first paint consistent with the actual 40:00 scores."""
    site = ROOT / "site"
    replay = json.loads((site / "reconnect-replay.json").read_text())
    landing = (site / "index.html").read_text()
    for mode in ("partition", "independent"):
        frame = replay[mode]["frames"][240]
        east, north, gliders, _ = frame
        errors = [math.hypot(x - east, y - north) for _, _, _, x, y in gliders[:3] if x is not None]
        assert f'data-landing-score="{mode}">{median(errors) / 1000:.2f} km<' in landing
    still = site / "reconnect-40m.webp"
    assert 0 < still.stat().st_size < 25_000, "the first-view evidence should stay compact"

def test_built_site_hosts_recording_and_pin(dist: Path) -> None:
    """Built Pages artifact serves the recording next to the pinned viewer."""
    sdk = pinned_sdk_version()
    index = dist / "index.html"
    assert index.is_file(), f"missing {index}"
    text = index.read_text()
    check_replay_fallback(text)
    assert 'href="./reconnect-receipt.json">Replay receipt</a>' in text
    receipt = json.loads((dist / "reconnect-receipt.json").read_text())
    assert receipt["receipt_version"] == 1 and receipt["run"]["seed"] == 1
    assert set(receipt["files"]) == {"reconnect-paired.rrd", "reconnect-replay.json"}
    assert receipt["files"]["reconnect-replay.json"]["schema"] == "shoal-reconnect-v1"
    for name, attributes in receipt["files"].items():
        artifact = dist / name
        assert attributes["bytes"] == artifact.stat().st_size, name
        with artifact.open("rb") as stream:
            assert attributes["sha256"] == hashlib.file_digest(stream, "sha256").hexdigest(), name
    assert (dist / "reconnect-40m.webp").read_bytes() == (ROOT / "site/reconnect-40m.webp").read_bytes()
    clip = dist / "shoal-rerun.gif"
    assert clip.is_file() and clip.stat().st_size > 0, f"missing published clip {clip}"
    assert f'content="{sdk}"' in text or f'data-rerun-version="{sdk}"' in text
    for name in ("ops.html", "ops.css", "ops.js", "strategy-sweep.svg"):
        path = dist / name
        assert path.is_file(), f"missing Results board file {path}"
    ops = (dist / "ops.html").read_text()
    assert 'class="bar docs-chrome"' in ops, "Results must share the docs chrome strip"
    assert ">Acoustic Frame Packing</h1>" in ops
    assert 'href="./docs/results.html">Read the study</a>' in ops
    assert 'class="chapter-meta"' not in ops and 'class="chapter-nav"' not in ops
    assert "Value per byte" in ops, "Results board should name the leading strategy"
    assert "strategy-sweep.svg" in ops, "Results board should show the sweep chart"
    assert ">ops<" not in ops, "cryptic ops label must not appear in Results chrome"
    # Source board must not hand-maintain the reading-path bar (inject fills it).
    ops_src = (ROOT / "site" / "ops.html").read_text()
    assert "inject_ops_chrome" in ops_src, "Results source must point at DOC_NAV inject"
    for name in ("shoal.rrd", "reconnect-paired.rrd", "reconnect-paired-legacy.rrd"):
        rrd = dist / name
        assert rrd.is_file() and rrd.stat().st_size > 0, f"missing recording at {rrd}"
        with rrd.open("rb") as stream:
            assert stream.read(4) == b"RRF2", f"invalid recording at {rrd}"
    viewer = dist / "vendor" / "web-viewer"
    for name in ("index.js", "re_viewer.js", "re_viewer_bg.wasm"):
        path = viewer / name
        assert path.is_file() and path.stat().st_size > 0, f"missing {path}"
    main_js = dist / "main.js"
    assert main_js.is_file(), "missing main.js"
    assert "web-viewer/index.js" in main_js.read_text()

    reconnect = dist / "reconnect-viewer.html"
    assert reconnect.is_file(), "missing interactive reconnect replay"
    player_markup = reconnect.read_text()
    fingerprint = re.search(r'src="\./reconnect-viewer-([0-9a-f]{16})\.js"', player_markup)
    assert fingerprint, "replay scripts and styles must not reuse a previous release URL"
    token = fingerprint[1]
    still = f"reconnect-40m-{token}.webp"
    assert f'src="./{still}"' in text, "the replay still must use the same release fingerprint"
    assert (dist / still).read_bytes() == (dist / "reconnect-40m.webp").read_bytes()
    for stem, suffix in (("reconnect-viewer", "js"), ("reconnect-controls", "css"),
                         ("reconnect-controls", "js"), ("navigation", "css")):
        asset = f"{stem}-{token}.{suffix}"
        assert f'"./{asset}"' in player_markup and (dist / asset).is_file(), asset
    versioned_module = (dist / f"reconnect-viewer-{token}.js").read_text()
    for stem, suffix in (("viewer-links", "js"), ("replay-scores", "js"),
                         ("reconnect-replay", "json")):
        asset = f"{stem}-{token}.{suffix}"
        assert f'"./{asset}"' in versioned_module and (dist / asset).is_file(), asset
    assert (dist / "reconnect-viewer.js").is_file(), "missing replay script asset"
    assert (dist / "reconnect-controls.js").is_file(), "missing React controls bundle"
    assert (dist / "reconnect-controls.css").is_file(), "missing React controls styles"
    assert 'href="./" aria-current="location">Viewers</a>' in reconnect.read_text()
    replay = json.loads((dist / "reconnect-replay.json").read_text())
    for mode in ("partition", "independent"):
        frames = replay[mode]["frames"]
        assert len(frames) == 361, f"{mode} replay needs one sample per slot"
        assert all(len(frame[2]) == 6 for frame in frames), f"{mode} replay lost vehicle data"

    docs = dist / "docs"
    architecture = docs / "architecture.html"
    assert architecture.is_file(), f"missing {architecture}"
    hub = docs / "index.html"
    assert hub.is_file(), "docs hub missing"
    overview = docs / "overview.html"
    assert overview.is_file(), "docs overview missing"
    overview_text = overview.read_text()
    assert "shoal-rerun.gif" not in overview_text, (
        "overview must not embed the Rerun GIF chain; media stays on the README / viewer"
    )
    assert 'align="center"' not in overview_text, (
        "overview must match sibling docs: prose, not a centered media chain"
    )
    principles = docs / "principles.html"
    assert principles.is_file(), "principles page missing"
    principles_text = principles.read_text()
    assert ">Principles</a></h1>" in principles_text, "principles title must match the doc-nav label"
    assert "traceability matrix" in principles_text and "R4.1" in principles_text, (
        "Principles must explain traceability with a concrete example"
    )
    assert "Spec before code" not in principles_text, (
        "reader-facing Principles must not contain agent workflow"
    )
    assert ">Overview</a></h1>" in overview_text, "overview title must match the doc-nav label"
    assert 'id="the-constraint"' in overview_text, "overview headings need stable deep-link ids"
    assert "The constraint" in overview_text, "overview must open the packing lesson"
    assert "Scope" in overview_text, "overview must state what the simulation isolates"
    assert "Reference run" in overview_text, "overview must describe the reference playback"
    assert "Why this demo exists" not in overview_text, "overview must not pitch why a demo exists"
    assert "What you watch" not in overview_text, "overview must not use soft-sell watch framing"
    assert "The question:" not in overview_text, "overview must not use the interviewer question hook"
    assert (docs / "adr" / "index.html").is_file(), "docs/adr index missing"
    hub_text = hub.read_text()
    assert ">Contents</h1>" in hub_text
    assert 'id="reference"' in hub_text and 'id="chapters"' in hub_text
    assert 'href="../navigation.css"' in hub_text
    assert re.search(r'href="shoal-book-[a-f0-9]+.css"', hub_text)
    assert 'href="results.html"' in hub_text
    assert 'id="mdbook-search-toggle"' in hub_text
    assert 'id="mdbook-sidebar-toggle"' in hub_text
    assert (dist / "docs-keys.js").is_file()
    shell = (dist / "navigation.css").read_text()
    assert ".docs-chrome" in shell and "--shoal-gutter" in shell
    assert "@apply" not in shell, "Pages must serve compiled Tailwind, not source directives"
    research = docs / "research.html"
    assert research.is_file(), "research page missing"
    research_text = research.read_text()
    assert "<table>" in research_text, "research notes must render as a table"
    assert ">Research</a></h1>" in research_text, "research title must match the doc-nav label"
    scenario = docs / "scenario.html"
    assert scenario.is_file(), "scenario page missing"
    scenario_text = scenario.read_text()
    assert ">Scenario</a></h1>" in scenario_text, "scenario title must match the doc-nav label"
    assert "A reference run" in scenario_text, "scenario must narrate the run before the defaults table"
    assert "\u2014" not in scenario_text and "\u2013" not in scenario_text, (
        "scenario must not use em or en dashes"
    )
    adr_index = (docs / "adr" / "index.html").read_text()
    architecture_markup = (docs / "architecture.html").read_text()
    for name in ("shoal-components.svg", "shoal-activity.svg", "shoal-sequence.svg"):
        assert f'src="images/{name}"' in architecture_markup
        assert (docs / "images" / name).is_file()
    assert ">Decisions</h1>" in adr_index, "decisions title must match the doc-nav label"
    arch = architecture.read_text()
    assert 'src="images/shoal-sequence.svg"' in arch, "ship the pre-rendered Mermaid sequence"
    # Published pages must not point at raw .md paths that 404 on Pages.
    broken = re.compile(
        r'href="(?:\./)?(?:docs/)?(?:ARCHITECTURE|ROADMAP|architecture|roadmap|CONTRIBUTING|README)\.md(?:#[^"]*)?"'
    )
    for html_path in list(docs.glob("*.html")) + list((docs / "adr").glob("*.html")):
        body = html_path.read_text()
        match = broken.search(body)
        assert match is None, f"{html_path} still links {match.group(0)}"
    # Hosted docs only ship images still linked from published markdown; README media stays on GitHub.
    for name in ("turn-taking.svg", "strategies.svg"):
        path = docs / "images" / name
        assert path.is_file(), f"scenario-linked image missing from Pages docs: {path}"
    assert not (docs / "images" / "shoal-rerun.gif").exists(), (
        "Rerun GIF must stay on the README media chain, not under hosted docs/"
    )
    assert not (docs / "images" / "shoal-hero.svg").exists(), (
        "hero SVG must stay on the README media chain, not under hosted docs/"
    )

    reqs = dist / "requirements"
    assert reqs.is_dir(), "requirements export missing"
    matrix = reqs / "traceability_matrix.html"
    assert matrix.is_file(), "requirements traceability matrix missing"
    matrix_text = matrix.read_text()
    assert "R4.1" in matrix_text, "matrix should list requirement UIDs"
    assert "crates/shoal-vehicle" in matrix_text, (
        "matrix should link Rust tests (bidirectional File column)"
    )
    assert "H-STALE" in matrix_text or "Hazard" in matrix_text, (
        "matrix should expose hazard links (7150.2D foothold)"
    )
    assert "D-PROTO" in matrix_text or "Design" in matrix_text, (
        "matrix should expose design links (7150.2D foothold)"
    )
    custom = list(reqs.rglob("custom.css"))
    assert custom, "StrictDoc dark theme custom.css missing from export"
    custom_text = custom[0].read_text()
    assert "#0b1014" in custom_text, "dark theme colors not present"
    assert "--accent: #6abcc9" in custom_text or "--accent:#6abcc9" in custom_text, (
        "requirements theme must share the site accent"
    )
    req_index = reqs / "index.html"
    assert req_index.is_file(), "requirements index missing"
    req_text = req_index.read_text()
    assert 'class="bar docs-chrome"' in req_text, (
        "requirements must share the docs chrome strip"
    )
    req_chrome = re.search(
        r'<header class="bar docs-chrome">(.*?)</header>', req_text, flags=re.S
    )
    assert req_chrome, "requirements must have the injected docs chrome"
    req_chrome_text = req_chrome.group(1)
    assert 'class="contents-panel"' in req_chrome_text
    assert 'aria-current="page">Requirements</a>' in req_chrome_text, (
        "requirements must mark itself current in doc-nav"
    )
    assert 'class="chapter-meta"' not in req_text
    assert 'class="chapter-nav"' not in req_text
    # Nested StrictDoc pages must resolve site-root links (not docs-relative ones).
    # Folder name follows the checkout directory (swarm locally, shoal on GitHub).
    nested = next(
        (
            p
            for p in reqs.rglob("*.html")
            if len(p.relative_to(reqs).parts) >= 3 and "_static" not in p.parts
        ),
        None,
    )
    assert nested is not None, "expected nested StrictDoc HTML under requirements/"
    nested_text = nested.read_text()
    depth = len(nested.relative_to(reqs).parts)
    climb = "../" * depth
    assert f'href="{climb}docs/' in nested_text or f'href="{climb}ops.html"' in nested_text, (
        f"nested requirements pages must climb to the site root for doc-nav ({nested})"
    )
    assert 'class="chapter-nav"' not in nested_text
    assert f'href="{climb}docs/index.html"' in nested_text, (
        f"nested Requirements must link to Contents ({nested})"
    )
    assert "layout_header" in (ROOT / "requirements" / "dark.css").read_text() or (
        "header__project_name" in (ROOT / "requirements" / "dark.css").read_text()
    ), "requirements theme should soften StrictDoc header under the book strip"
    adr_index = (docs / "adr" / "index.html").read_text()
    assert "Back to the docs hub" not in adr_index, (
        "Decisions must not add a second door under the chapter pager"
    )
    assert "Back to the docs home" not in adr_index, (
        "Decisions must not add a second door under the chapter pager"
    )



SITE_URL = "https://example.invalid/shoal/"
NAV_LINK = re.compile(r'<a href="([^"]+)"(?: aria-current="([^"]+)")?>([^<]+)</a>')
TOP_LEVEL = (
    ("Docs", "docs/"), ("API", "rustdoc/"),
    ("Viewers", ""),
)
START_HERE = (("Shoal in five minutes", "docs/walkthrough.html"),)
CHAPTERS = (
    ("Overview", "docs/overview.html"), ("Scenario", "docs/scenario.html"), ("Acoustic Frame Packing", "docs/results.html"),
    ("Architecture", "docs/architecture.html"), ("Network Partition vs. Independent Loss", "docs/reconnect.html"),
    ("Dead-Reckoning Drift", "docs/navigation-drift.html"),
    ("Tracer Persistence After a Source Switch", "docs/passive-plume.html"),
)
REFERENCE = (
    ("Glossary", "docs/glossary.html"), ("Subject index", "docs/subject-index.html"),
    ("Principles", "docs/principles.html"), ("Requirements", "requirements/"), ("Research", "docs/research.html"),
    ("Decisions", "docs/adr/"), ("Roadmap", "docs/roadmap.html"), ("Contributing", "docs/contributing.html"),
)
DOC_PAGES = START_HERE + CHAPTERS + REFERENCE
WHALE_ARCHIVE = (
    ("Plume replay walkthrough", "docs/walkthrough.html"),
    ("Network Partition vs. Independent Loss", "docs/reconnect.html"),
    ("Dead-Reckoning Drift", "docs/navigation-drift.html"),
    ("Tracer Persistence After a Source Switch", "docs/passive-plume.html"),
    ("Overview", "docs/overview.html"),
    ("Scenario", "docs/scenario.html"),
    ("Plume architecture", "docs/architecture.html"),
    ("Acoustic Frame Packing", "docs/results.html"),
)




def resolve_local_link(dist: Path, route: str, href: str) -> str:
    url = urljoin(urljoin(SITE_URL, route), href)
    assert url.startswith(SITE_URL), f"{route}: {href!r} points outside the site"
    relative = urlsplit(url).path.removeprefix("/shoal/")
    path = dist / relative
    if path.is_dir():
        path /= "index.html"
    assert path.is_file(), f"{route}: {href!r} does not resolve to a page"
    return relative


def check_shared_header(dist: Path, page: Path, section: str, chapter: str = "") -> None:
    route = page.relative_to(dist).as_posix()
    text = page.read_text()
    headers = re.findall(r'<header class="bar docs-chrome">(.*?)</header>', text, re.S)
    assert len(headers) == 1, f"{route}: expected one header"
    header = headers[0]
    views = re.search(r'<nav class="view-tabs"[^>]*>(.*?)</nav>', header, re.S)
    assert views, f"{route}: missing site destinations"
    links = NAV_LINK.findall(views[1])
    assert [(label, resolve_local_link(dist, route, href)) for href, _, label in links] == list(TOP_LEVEL), route
    current = "location" if (section == "Docs" and chapter) or route == "whale-watch.html" else "page"
    assert [(label, value) for _, value, label in links if value] == [(section, current)], route
    assert 'class="project-link" href="https://github.com/benracine/shoal">GitHub</a>' in header, route
    picker = re.search(r'<nav class="contents-panel"[^>]*>(.*?)</nav>', header, re.S)
    rail = re.search(r'<aside class="contents-rail"><nav aria-label="Contents">(.*?)</nav>', text, re.S)
    if not chapter:
        assert not picker and not rail, route
        return
    assert picker and "<summary>Contents</summary>" in header, route
    if chapter == "Requirements":
        assert not rail, f"{route}: do not crowd StrictDoc's own navigation"
    else:
        assert rail and rail[1] == picker[1], route
    links = NAV_LINK.findall(picker[1])
    pages = DOC_PAGES
    if (dist / "whale-watch.html").is_file():
        pages = (
            ("Before the ship arrives", "docs/whale-watch.html"),
            ("Whale-watch architecture", "docs/whale-watch-architecture.html"),
            ("How we checked it", "docs/whale-watch-verification.html"),
            *WHALE_ARCHIVE,
            *REFERENCE,
        )
    assert [(label, resolve_local_link(dist, route, href)) for href, _, label in links] == list(pages), route
    assert [(label, value) for _, value, label in links if value] == [(chapter, "page")], route


# @relation(R2.5, scope=function)
def test_built_navigation(dist: Path) -> None:
    """Check all shared destinations, contents presentations, and page turns."""
    for label, route in TOP_LEVEL:
        page = dist / route
        check_shared_header(dist, page / "index.html" if page.is_dir() else page, label)
    book = dist / "docs"
    is_whale = (dist / "whale-watch.html").is_file()
    order = [route.removeprefix("docs/") for _, route in (WHALE_ARCHIVE if is_whale else CHAPTERS)]
    toc = (book / "toc.html").read_text()
    chapter_links = re.findall(r'<a href="([^"]+)" target="_parent">', toc)
    assert [link for link in chapter_links if link in order] == order
    for previous, following in zip(order, order[1:]):
        text = (book / previous).read_text()
        assert re.search(rf'<a rel="next prefetch" href="{re.escape(following)}"', text)
        assert f'rel="prev" href="{previous}"' in (book / following).read_text()
    chapter = (book / "results.html").read_text()
    assert 'href="../ops.html"' in chapter
    score_tables = [table for table in re.findall(r"<table>(.*?)</table>", chapter, re.S)
                    if "<th>Configured frame loss</th>" in table]
    assert len(score_tables) == 1, "the book must report the main sweep exactly once"
    table = re.search(r"<tbody>(.*?)</tbody>", score_tables[0], re.S)
    assert table, "the sweep table must contain measured scores"
    chart_series = re.findall(r"values: \[([0-9, ]+)\]", (dist / "ops.js").read_text())
    assert len(chart_series) == 3, "expected the three published packing rules"
    expected = list(zip(*(map(int, series.split(",")) for series in chart_series), strict=True))
    displayed = [
        tuple(int(cell.replace(",", "")) for cell in re.findall(r"<td[^>]*>([\d,]+) m</td>", row))
        for row in re.findall(r"<tr>(.*?)</tr>", table[1], re.S)
    ]
    assert displayed == expected, "the Results chapter and published chart disagree"
    first = "whale-watch.html" if (dist / "whale-watch.html").is_file() else "overview.html"
    assert f'rel="next prefetch" href="{first}"' in (book / "index.html").read_text()
    assert 'rel="prev" href="index.html"' in (book / first).read_text()
    if first == "whale-watch.html":
        hub = (book / "index.html").read_text()
        assert hub.index('id="whale-watch"') < hub.index('id="earlier-experiments"') < hub.index('id="original-plume-model"')
        assert 'rel="next prefetch" href="../rustdoc/"' in (book / "results.html").read_text()
        for previous, following in (("whale-watch.html", "whale-watch-architecture.html"), ("whale-watch-architecture.html", "whale-watch-verification.html")):
            assert f'rel="next prefetch" href="{following}"' in (book / previous).read_text()
            assert f'rel="prev" href="{previous}"' in (book / following).read_text()
        assert 'rel="next prefetch" href="../rustdoc/"' in (book / "whale-watch-verification.html").read_text()
        assert 'rel="prev" href="index.html#earlier-experiments"' in (book / "walkthrough.html").read_text()
        requirements, = (dist / "requirements").rglob("r7-whale-watch.sdoc.html")
        trace = (book / "whale-watch-verification.html").read_text()
        assert "<table" not in trace, "each verification entry must fit without table scrolling"
        check_test_source_links(trace)
        design = requirements.with_name("whale-watch-design.sdoc.html")
        design_path = design.relative_to(dist).as_posix()
        design_html = design.read_text()
        study_html = (book / "whale-watch.html").read_text()
        assert f'href="../{design_path}"' in study_html
        assert "whale-watch-design.sdoc.html#DOC-WHALE-WATCH-DESIGN" in requirements.read_text()
        assert "r7-whale-watch.sdoc.html#R7" in design_html
        assert "W3 split-relay verification fixture" in design_html
        target = requirements.relative_to(dist).as_posix()
        for index in range(1, 5):
            assert f'href="../{target}#R7-{index}"' in trace
            assert f'id="R7-{index}"' in requirements.read_text()
        check_shared_header(dist, dist / "whale-watch.html", "Viewers")
    for page in [book / "index.html", *(book / item for item in chapter_links)]:
        check_shared_header(dist, page, "Docs")
    for route, anchors in (
        ("navigation-drift.html", ("what-happened",)),
        ("reconnect.html", ("first-result",)),
        ("architecture.html", ("component-diagram", "simulation-loop", "one-frame-from-sender-to-receiver",
                               "state-and-messages", "invariants", "code-map", "diagram-source", "deferred")),
    ):
        text = (book / route).read_text()
        assert all(f'id="{anchor}"' in text for anchor in anchors), route
    bevy = (dist / "bevy-replay.html").is_file()
    destinations = (
        ("rustdoc/index.html", "docs/whale-watch-verification.html" if first == "whale-watch.html" else CHAPTERS[-1][1], ""),
        ("index.html", "rustdoc/", "docs/whale-watch.html" if first == "whale-watch.html" else "reconnect-viewer.html"),
        ("reconnect-viewer.html", "", "bevy-replay.html" if bevy else None),
    )
    if first == "whale-watch.html":
        destinations += (("whale-watch.html", "rustdoc/", "docs/whale-watch.html"),)
    if bevy:
        destinations += (("bevy-replay.html", "reconnect-viewer.html", None),)
    for route, previous, following in destinations:
        text = (dist / route).read_text()
        assert re.search(r'<script src="[^"]*docs-keys(?:-[0-9a-f]{16})?\.js" defer>', text), route
        for direction, destination in (("prev", previous), ("next", following)):
            link = re.search(rf'class="chapter-{direction}" href="([^"]+)"', text)
            if destination is None:
                assert not link, route
            else:
                assert link and resolve_local_link(dist, route, link[1]) == destination, route
    for page in (dist / "requirements").rglob("*.html"):
        check_shared_header(dist, page, "Docs", "Requirements")
        route = page.relative_to(dist).as_posix()
        assert 'navigation.css">' in page.read_text(), f"{route}: missing shared stylesheet"

    rustdoc = dist / "rustdoc"
    api_index = (rustdoc / "index.html").read_text()
    if first == "whale-watch.html":
        assert 'id="whale-source"' in api_index
        assert 'href="../docs/whale-watch-verification.html"' in api_index
        assert all(name in api_index for name in ("whale_watch.rs#", "evidence.rs#", "rrd.rs#"))
    else:
        assert 'id="whale-source"' not in api_index
    frame = '<iframe class="rustdoc-frame" name="shoal-rustdoc" src="./shoal_environment/" title="Shoal API reference"></iframe>'
    assert frame in api_index, "API must open the generated environment reference inline"
    crates = ["shoal_environment", "shoal_protocol", "shoal_sim", "shoal_vehicle"]
    expected_crates = [(crate.replace("_", "-"), f"rustdoc/{crate}/") for crate in crates]
    rail = re.search(r'<nav class="section-switcher crate-rail"[^>]*>(.*?)</nav>', api_index)
    assert rail and rail.start() < api_index.index("<main"), "API must have a crate rail"
    assert rail[1].count('target="shoal-rustdoc"') == len(crates), "crate links must open inside the API tab"
    assert [(label, resolve_local_link(dist, "rustdoc/index.html", href))
            for href, _, label in NAV_LINK.findall(rail[1].replace(' target="shoal-rustdoc"', ""))] == expected_crates
    for crate in crates:
        assert (rustdoc / crate / "index.html").is_file(), f"missing generated docs for {crate}"
    source_pages = list((rustdoc / "src").rglob("*.html"))
    assert source_pages, "expected generated Rust source pages"
    for page in rustdoc.rglob("*.html"):
        text = page.read_text()
        if 'id="main-content"' not in text:
            continue  # Rustdoc also emits light-weight redirect pages.
        route = page.relative_to(dist).as_posix()
        trail = re.search(r'<p class="shoal-api-links">(.*?)</p>', text)
        assert trail, f"{route}: missing API return link"
        assert trail[1].count('target="_top"') == 2, f"{route}: site links must leave the frame"
        assert [
            (label, resolve_local_link(dist, route, href))
            for href, _, label in NAV_LINK.findall(trail[1].replace(' target="_top"', ""))
        ] == [("API", "rustdoc/"), ("Shoal Docs", "docs/")], route
        if 'class="sidebar-elems"' in text:
            switcher = re.search(r'<details class="shoal-crates">(.*?)</details>', text)
            assert switcher and switcher.start() < text.index("<main"), route
            assert [(label, resolve_local_link(dist, route, href))
                    for href, _, label in NAV_LINK.findall(switcher[1])] == expected_crates, route

    assert (dist / "navigation.css").is_file()


def test_reference_pages(dist: Path) -> None:
    """Keep standalone references out of the reading sequence and check links."""
    pages = (
        ("glossary.html", "Glossary"),
        ("subject-index.html", "Subject index"),
    )
    for file, title in pages:
        hub = (dist / "docs" / "index.html").read_text()
        assert f'<a href="{file}">{title}</a>' in hub, f"Docs Home lost the {title} link"
        route = f"docs/{file}"
        body = (dist / route).read_text().split('<main>', 1)[1].split('</main>', 1)[0]
        assert 'class="chapter-nav"' not in body
        assert re.search(rf'<h1[^>]*><a [^>]*>{title}</a></h1>', body)
        for href in re.findall(r'<a href="([^"]+)">', body):
            if urlsplit(href).scheme:
                continue
            dest = resolve_local_link(dist, route, href)
            frag = urlsplit(href).fragment
            if frag:
                assert f'id="{frag}"' in (dist / dest).read_text(), f"{route}: broken link {href}"


def test_optional_bevy_preview(dist: Path) -> None:
    """The JS replay links to Bevy only when the renderer is actually bundled."""
    preview = dist / "bevy-replay.html"
    expected = [("./", "Rerun"), ("./reconnect-viewer.html", "JavaScript")]
    routes = [("index.html", "Rerun"), ("reconnect-viewer.html", "JavaScript")]
    if preview.is_file():
        expected.append(("./bevy-replay.html", "Bevy"))
        routes.append(("bevy-replay.html", "Bevy"))
    for route, active in routes:
        markup = (dist / route).read_text()
        tabs = re.search(r'<nav class="renderer-tabs section-switcher"[^>]*>(.*?)</nav>', markup, re.S)
        assert tabs, route
        if route == "index.html" and (dist / "whale-watch.html").is_file():
            archive = markup.index('<details id="earlier-experiments">')
            assert archive < tabs.start() < markup.index("</details>", archive), route
        else:
            assert tabs.start() < markup.index("<main"), route
        assert markup.count("renderer-tabs section-switcher") == 1, route
        assert [(href, label) for href, _, label in NAV_LINK.findall(tabs[1])] == expected
        assert [(label, value) for _, value, label in NAV_LINK.findall(tabs[1]) if value] == [(active, "page")]
        section = re.search(r'<nav class="view-tabs"[^>]*>(.*?)</nav>', markup, re.S)
        assert section
        assert [(label, value) for _, value, label in NAV_LINK.findall(section[1]) if value] == [
            ("Viewers", "page" if active == "Rerun" else "location")
        ], route
    assert (dist / "viewer-links.js").is_file()
    if preview.is_file():
        text = preview.read_text()
        assert '<main class="renderer-page" data-page-turn>' in text
        assert re.search(r'src="\./bevy-preview-[0-9a-f]{16}\.js"', text) and 'id="bevy-canvas"' in text
        assert 'aria-current="location">Viewers</a>' in text
        assert 'class="chapter-prev" href="./reconnect-viewer.html"' in text
        for asset in ("bevy-preview.js", "bevy-preview.css",
                      "bevy-runtime/shoal_bevy_preview.js", "bevy-runtime/shoal_bevy_preview_bg.wasm"):
            assert (dist / asset).stat().st_size > 0, f"missing preview asset {asset}"


def test_passive_plume_page(dist: Path) -> None:
    """The experiment is reachable and only offers downloads when packaged."""
    home = (dist / "docs" / "index.html").read_text()
    assert '<a href="passive-plume.html">Tracer Persistence After a Source Switch</a>' in home
    page = (dist / "docs" / "passive-plume.html").read_text()
    assert '<h1 id="tracer-persistence-after-a-source-switch">' in page
    assert 'id="when-the-plume-source-moves"' in page
    next_page = "overview.html" if (dist / "whale-watch.html").is_file() else "../rustdoc/"
    assert f'rel="next prefetch" href="{next_page}"' in page
    for name in ("passive-plume.rrd", "passive-plume-probes.csv"):
        asset = dist / name
        assert (f'href="../{name}" download' in page) == asset.is_file()
        if asset.is_file():
            assert asset.stat().st_size > 0, f"empty plume experiment artifact {name}"


def test_reviewer_walkthrough(dist: Path) -> None:
    """Both recorded answers are discoverable and the local run is opt-in."""
    page = (dist / "docs" / "walkthrough.html").read_text()
    for landing, prefix in ((dist / "index.html", "./docs/"), (dist / "docs" / "index.html", "")):
        is_whale_book = not prefix and (dist / "whale-watch.html").is_file()
        title = "Plume replay walkthrough" if is_whale_book else "Shoal in five minutes"
        assert f'href="{prefix}walkthrough.html">{title}</a>' in landing.read_text()
    assert 'href="../reconnect-viewer.html?t=2400"' in page
    assert 'href="navigation-drift.html#what-happened"' in page
    assert 'href="http://127.0.0.1:8787/?preset=interview"' in page
    assert 'class="chapter-nav"' not in page
    for name in ("navigation-drift.svg", "navigation-drift.rrd", "navigation-drift-samples.csv"):
        asset = dist / name
        assert (f'"../{name}"' in page) == asset.is_file()
        if asset.is_file():
            assert asset.stat().st_size > 0


def test_reconnect_replay_uses_the_glide_profile(site: Path) -> None:
    """Both 3D renderers use the same corrected recording, not the archived cycle."""
    data_path = site / "reconnect-replay.json"
    pair = json.loads(data_path.read_text())
    fleet, scattered = (pair[mode]["frames"] for mode in ("partition", "independent"))
    assert len(fleet) == len(scattered) == 361
    for step, (split_frame, scattered_frame) in enumerate(zip(fleet, scattered, strict=True)):
        split, control = split_frame[2], scattered_frame[2]
        assert len(split) == len(control) == 6
        for glider, (record, reference) in enumerate(zip(split, control, strict=True)):
            assert record[:3] == reference[:3], "the two conditions must share the same tracks"
            t = (step * 10 + glider * 800) % 6_400
            depth = (3_200 - abs(t - 3_200)) / 8
            assert math.isclose(record[2], depth, abs_tol=0.051), "wrong or stale dive profile"
    assert '"./reconnect-replay.json"' in (site / "reconnect-viewer.js").read_text()
    bevy_module = site / "bevy-preview.js"
    if bevy_module.is_file():
        assert 'fetch("./reconnect-replay.json")' in bevy_module.read_text()


def test_published_sweep_matches_the_data() -> None:
    """The chart and board must come from a complete published seed sweep."""
    from chart_sweep import ORDER, aggregate_rows, load_rows_csv, render_svg, series_from_agg

    rows = load_rows_csv(ROOT / "docs" / "data" / "sweep.csv")
    expected = {(seed, loss, rule) for seed in range(1, 101)
                for loss in (0.0, 0.1, 0.3, 0.5) for rule in ORDER}
    keys = {(int(row["seed"]), float(row["loss"]), row["strategy"]) for row in rows}
    assert len(rows) == len(expected) and keys == expected, "incomplete 100-seed sweep"
    losses, series = series_from_agg(aggregate_rows(rows))
    svg = render_svg(losses, series, seeds=100)
    for path in (ROOT / "site" / "strategy-sweep.svg", ROOT / "docs" / "images" / "strategy-sweep.svg"):
        assert path.read_text() == svg, f"{path.name}: regenerate from docs/data/sweep.csv"
    values = re.findall(r"values: \[([0-9, ]+)\]", (ROOT / "site" / "ops.js").read_text())
    assert len(values) == len(ORDER)
    for rule, values_for_rule in zip(ORDER, values, strict=True):
        assert [int(value) for value in values_for_rule.split(",")] == [round(x) for x in series[rule]]


def test_physics_control_receipts() -> None:
    scripts = ROOT / "scripts"
    fixtures = ROOT / "docs" / "data"
    ordered = subprocess.check_output([sys.executable, scripts / "field_fit_burst_order.py", "--csv"])
    assert ordered == (fixtures / "acoustic-loss-order-pairs.csv").read_bytes()
    subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", scripts,
                    "-p", "test_field_fit_burst_order.py"], check=True)
    subprocess.run([sys.executable, scripts / "check_passive_tracks.py",
                    fixtures / "passive-plume-track-samples.csv"], check=True, stdout=subprocess.DEVNULL)


def main() -> None:
    test_site_source_pins_matching_viewer()
    test_landing_scores_are_from_the_replay()
    test_published_sweep_matches_the_data()
    test_physics_control_receipts()
    test_reconnect_replay_uses_the_glide_profile(ROOT / "site")
    check_replay_fallback((ROOT / "site" / "index.html").read_text())
    print(f"source OK: site pins Rerun {PIN} for the reference and paired reconnect recordings")
    if len(sys.argv) > 1:
        dist = Path(sys.argv[1])
        test_built_site_hosts_recording_and_pin(dist)
        test_reconnect_replay_uses_the_glide_profile(dist)
        assert (dist / "reconnect-replay.json").read_bytes() == (ROOT / "site" / "reconnect-replay.json").read_bytes()
        test_built_navigation(dist)
        test_reference_pages(dist)
        test_optional_bevy_preview(dist)
        test_passive_plume_page(dist)
        test_reviewer_walkthrough(dist)
        print(f"dist OK: {dist}")


if __name__ == "__main__":
    main()
