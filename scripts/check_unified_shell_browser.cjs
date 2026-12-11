"use strict";

// Serve the built Pages artifact, e.g.:
// SHOAL_PUBLIC_PREVIEW=http://localhost:8917/shoal/ node scripts/check_unified_shell_browser.cjs
const assert = require("node:assert/strict");
const {chromium} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8917/shoal/";
const widths = [320, 390, 412, 768, 1150, 1440];
const surfaces = [
  {name:"Docs", route:"docs/overview.html", top:"Docs", rail:"#mdbook-sidebar", narrow:true},
  {name:"Rust API", route:"rustdoc/", top:"Rust API", rail:"nav.crate-rail", narrow:true},
  {name:"Rerun", route:"", top:"Results", rail:"nav.renderer-tabs", renderer:"Rerun"},
  {name:"JavaScript", route:"reconnect-viewer.html", top:"Results", rail:"nav.renderer-tabs", renderer:"JavaScript"},
  {name:"Bevy", route:"bevy-replay.html", top:"Results", rail:"nav.renderer-tabs", renderer:"Bevy"},
];
const close = (a, b, message, epsilon = 1.5) =>
  assert.ok(Math.abs(a - b) <= epsilon, `${message}: got ${a}, expected ${b}`);
const results = [];

async function offlineEngine(page) {
  await page.route(url => /\/(?:vendor\/web-viewer|bevy-runtime)\/|\.(?:wasm|rrd)$/.test(url.pathname), route => route.abort());
}

async function read(page, surface, width) {
  const response = await page.goto(new URL(surface.route, base).href);
  assert.equal(response.status(), 200, surface.route);
  const header = page.getByRole("navigation", {name:"Shoal views"});
  assert.deepEqual(await header.getByRole("link").allTextContents(), ["Docs", "Rust API", "Results"]);
  const globalDestination = new URL(await header.getByRole("link", {name:"Results", exact:true}).getAttribute("href"), page.url());
  assert.equal(globalDestination.href, new URL("", base).href);
  const active = header.locator("[aria-current]");
  assert.equal(await active.count(), 1);
  assert.equal(await active.textContent(), surface.top);
  assert.match(await active.getAttribute("aria-current"), /^(page|location)$/);
  if (width <= 640) {
    const mobile = await page.locator("header.docs-chrome").evaluate(node => {
      const links = [...node.querySelectorAll("a")];
      const github = node.querySelector(".project-link");
      return {
        rows: new Set(links.map(link => Math.round(link.getBoundingClientRect().y))).size,
        icon: getComputedStyle(github, "::before").maskImage,
        fontSize: getComputedStyle(github).fontSize,
        githubWidth: github.getBoundingClientRect().width,
      };
    });
    assert.equal(mobile.rows, 1, "mobile header items stay on one row");
    assert.notEqual(mobile.icon, "none", "mobile GitHub link shows an icon");
    assert.equal(mobile.fontSize, "0px", "mobile GitHub label is visually replaced by its icon");
    assert.ok(mobile.githubWidth >= 44, "GitHub icon keeps a full-size touch target");
  }
  if (surface.renderer) {
    const rail = page.getByRole("navigation", {name:"Replay renderers"});
    assert.deepEqual(await rail.getByRole("link").allTextContents(), ["Rerun", "JavaScript", "Bevy"]);
    assert.equal(await rail.locator("[aria-current=page]").textContent(), surface.renderer);
  }
  if (surface.name === "Rust API") {
    assert.deepEqual(await page.getByRole("navigation", {name:"Rust crates"}).getByRole("link").allTextContents(),
      ["shoal-environment", "shoal-protocol", "shoal-sim", "shoal-vehicle"]);
  }
  return page.evaluate(({rail, surface, width}) => {
    const box = e => {
      const rect = e.getBoundingClientRect(), c = getComputedStyle(e);
      return {x:rect.x, y:rect.y, width:rect.width, height:rect.height,
        left:parseFloat(c.paddingLeft), right:parseFloat(c.paddingRight), color:c.backgroundColor,
        position:c.position, display:c.display, transform:c.transform};
    };
    const header = box(document.querySelector("header.docs-chrome"));
    const main = box(document.querySelector("main"));
    const nav = document.querySelector(rail);
    const title = document.querySelector("main h1");
    const navLinks = Array.from(nav?.querySelectorAll("a") || []).map(box);
    const cta = document.querySelector(".watch-comparison");
    const ctaStyle = cta && getComputedStyle(cta);
    const body = getComputedStyle(document.body).backgroundColor;
    const background = body === "rgba(0, 0, 0, 0)" ? getComputedStyle(document.documentElement).backgroundColor : body;
    return {surface, width, scroll:document.documentElement.scrollWidth, header,
      rail:nav ? box(nav) : null, navLinks, title:title ? box(title) : null, main,
      innerLeft:main.x+main.left, innerWidth:main.width-main.left-main.right,
      background, ctaColors:ctaStyle ? [ctaStyle.color, ctaStyle.backgroundColor] : null};
  }, {rail:surface.rail,surface:surface.name,width});
}

function contrast(colors) {
  const luminance = css => css.match(/[\d.]+/g).slice(0, 3).map(Number)
    .map(n => n / 255).map(n => n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4)
    .reduce((sum, n, i) => sum + n * [0.2126, 0.7152, 0.0722][i], 0);
  const levels = colors.map(luminance);
  return (Math.max(...levels) + 0.05) / (Math.min(...levels) + 0.05);
}

function verifyGeometry(m, gutter, commonHeader) {
  const {width, surface, header, rail, main, innerLeft, innerWidth} = m;
  const desk = width >= 1150;
  assert.equal(m.scroll, width, "horizontal overflow");
  close(header.x, 0, "header starts at left edge");
  close(header.y, 0, "header starts at top");
  close(header.width, width, "header spans viewport");
  close(header.left, gutter, "header left gutter");
  close(header.right, gutter, "header right gutter");
  assert.equal(header.color, commonHeader.color, "shared header pigment");
  assert.equal(m.background, "rgb(11, 16, 20)", "shared page background");
  if (surface === "Rerun") {
    assert.ok(m.ctaColors && contrast(m.ctaColors) >= 4.5, "primary link meets text contrast");
  }
  close(header.height, commonHeader.height, "shared header height");
  assert.ok(main.y >= header.height - 1, "content starts below header");
  if (!desk) close(innerLeft, gutter, "content lines up to the phone/tablet gutter");
  if (!desk && surface !== "Docs") {
    close(rail.x, gutter, "switcher aligns to phone/tablet gutter");
    close(rail.width, width - 2*gutter, "switcher respects both gutters");
    assert.ok(rail.y + rail.height <= main.y + 1, "compact switcher above main");
    const rows = new Set(m.navLinks.map(link => Math.round(link.y)));
    const maxRows = surface === "Rust API" ? 2 : 1;
    assert.ok(rows.size <= maxRows, `compact switcher at most ${maxRows} row(s); got ${rows.size}`);
    assert.ok(m.navLinks.every(link => link.height >= 43.5), "switcher links keep a phone-size hit area");
  }
  if (desk) {
    assert.equal(rail.position, surface === "Docs" ? "fixed" : "sticky");
    close(rail.x, 0, "desktop rail starts at edge");
    close(rail.width, 208, "shared desktop rail width");
    assert.ok(rail.y >= header.height - 1, "desktop rail starts below header");
    const room = width - rail.width - 2*gutter;
    const narrow = ["Docs", "Rust API"].includes(surface);
    const content = narrow ? Math.min(740, room) : room;
    close(innerWidth, content, narrow ? "readable capped column" : "full replay column");
    close(innerLeft, rail.width+(width-rail.width-content)/2, "aligned, centered view in the content slot");
    if (!narrow) assert.ok(innerWidth >= 850, "playback has a wide stage");
  }
}

async function navigateNative(page) {
  await page.goto(new URL("docs/", base).href);
  assert.equal(await page.locator("#mdbook-content main h1").textContent(), "Contents");
  const sidebar = page.locator("#mdbook-sidebar");
  if (await page.locator("#mdbook-sidebar-toggle").getAttribute("aria-expanded") !== "true") {
    await page.locator("#mdbook-sidebar-toggle").click();
  }
  await sidebar.getByRole("link", {name:/Architecture/}).waitFor();
  await page.locator("#mdbook-search-toggle").click();
  const search = page.locator("#mdbook-searchbar");
  await search.fill("dead reckoning");
  await search.press("End");
  await page.locator("#mdbook-searchresults").getByRole("link", {name:/Navigation drift/}).first().click();
  assert.match(new URL(page.url()).pathname, /\/docs\/navigation-drift\.html$/);
  await page.getByRole("navigation", {name:"Shoal views"}).getByRole("link", {name:"Rust API",exact:true}).click();
  await page.waitForURL(new URL("rustdoc/", base).href);
  const back = await page.locator("a.chapter-prev").getAttribute("href");
  assert.equal(new URL(back,page.url()).href, new URL("docs/passive-plume.html",base).href);
  await page.goto(new URL(back,page.url()).href);
  await page.keyboard.press("ArrowRight");
  await page.waitForURL(new URL("rustdoc/", base).href);
  await page.getByRole("navigation", {name:"Shoal views"}).getByRole("link", {name:"Results",exact:true}).click();
  await page.waitForURL(new URL("",base).href);
  assert.equal(await page.getByRole("navigation", {name:"Replay renderers"}).locator("[aria-current=page]").textContent(), "Rerun");
}

(async () => {
  const browser = await chromium.launch({executablePath:process.env.SHOAL_CHROMIUM,
    args:["--disable-gpu","--disable-webgl","--disable-blink-features=WebGPU"]});
  const errors = [];
  try {
    for (const width of widths) {
      const phone = width <= 412;
      const context = await browser.newContext({viewport:{width,height:900},hasTouch:phone,isMobile:phone});
      const curves = [];
      for (const surface of surfaces) {
        const page = await context.newPage();
        try { await offlineEngine(page); curves.push(await read(page,surface,width)); }
        catch (error) { errors.push(`${width} ${surface.name}: ${error.message}`); }
        finally { await page.close(); }
      }
      const anchor = curves.find(m => m.surface === "Rerun")?.header;
      const gutter = Math.max(12,Math.min(width*.025,28));
      for (const m of curves) {
        results.push(m);
        // Keep reporting across all widths and surfaces instead of stopping at the first drift.
        try { verifyGeometry(m,gutter,anchor); }
        catch (error) { errors.push(`${width} ${m.surface}: ${error.message}`); }
      }
      if ([412,1440].includes(width)) {
        const page = await context.newPage();
        try { await offlineEngine(page); await navigateNative(page); }
        catch (error) { errors.push(`${width} Docs → Rust API → Results: ${error.message}`); }
        finally { await page.close(); }
      }
      await context.close();
    }
  } finally {
    if (process.env.SHOAL_GEOMETRY_JSON) require("node:fs").writeFileSync(process.env.SHOAL_GEOMETRY_JSON,JSON.stringify(results,null,2));
    await browser.close();
  }
  assert.deepEqual(errors, []);
  console.log("Five surfaces × six widths; shared gutters, navigation, native Contents and search passed.");
})().catch(error => { console.error(error);process.exitCode = 1; });
