"use strict";

// Serve the complete site/dist, then set SHOAL_PUBLIC_PREVIEW to its URL.
const assert = require("node:assert/strict");
const {chromium} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";
const pages = [
  ["", "Replay renderers", "Rerun"],
  ["reconnect-viewer.html", "Replay renderers", "JavaScript"],
  ["bevy-replay.html", "Replay renderers", "Bevy"],
  ["rustdoc/", "Rust crates", null],
];

async function checkBounds(browser) {
  for (const width of [390, 1149, 1150, 1440]) {
    const page = await browser.newPage({
      viewport: {width, height: 900}, javaScriptEnabled: false,
    });
    for (const [route, label, active] of pages) {
      await page.goto(new URL(route, base).href);
      const navigation = page.getByRole("navigation", {name: label});
      assert.equal(await navigation.count(), 1, route);
      const header = page.getByRole("navigation", {name: "Shoal views"});
      assert.deepEqual(await header.getByRole("link").allTextContents(), ["Docs", "API", "Viewers"], route);
      assert.equal(await header.locator("[aria-current]").textContent(), active ? "Viewers" : "API");
      const rail = await navigation.boundingBox();
      const main = await page.locator("main").boundingBox();
      assert.ok(rail && main, route);
      // Exact reading and viewer widths are covered by check_unified_shell_browser.
      assert.ok(main.width >= Math.min(width, 390) - 1, `content does not collapse: ${route} ${width}`);
      if (width >= 1150) {
        assert.ok(rail.x + rail.width <= main.x + 1, `rail beside content: ${route} ${width}`);
        assert.equal(await navigation.evaluate((node) => getComputedStyle(node).position), "sticky");
      } else {
        assert.ok(rail.y + rail.height <= main.y + 1, `switcher above main: ${route} ${width}`);
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
      if (active) {
        assert.equal(await navigation.locator("[aria-current=page]").textContent(), active);
      } else {
        assert.deepEqual(await navigation.getByRole("link").allTextContents(), [
          "shoal-environment", "shoal-protocol", "shoal-sim", "shoal-vehicle",
        ]);
      }
    }
    await page.close();
  }
}

async function checkReaderContents(browser) {
  await checkPhoneContentsDrawer(browser);
  for (const width of [412, 1440]) {
    const page = await browser.newPage({viewport: {width, height: 900}, isMobile: width < 500, hasTouch: width < 500});
    await page.goto(new URL("docs/", base).href);
    assert.deepEqual(await page.getByRole("navigation", {name: "Shoal views"}).getByRole("link").allTextContents(), ["Docs", "API", "Viewers"]);
    assert.equal(await page.locator(".contents-index").evaluate(node => getComputedStyle(node).display), "block");
    assert.equal(await page.locator("#mdbook-content main h1").textContent(), "Contents");
    const header = await page.locator("header.docs-chrome").boundingBox();
    assert.equal(header.x, 0);
    assert.equal(header.y, 0);
    assert.equal(header.width, width);
    await page.locator("#mdbook-search-toggle").click();
    const search = page.locator("#mdbook-searchbar");
    await search.fill("dead reckoning");
    await search.press("End");
    await page.locator("#mdbook-searchresults").getByRole("link", {name: /Navigation drift/i}).first().waitFor();
    await page.goto(new URL("docs/overview.html", base).href);
    if (width < 500) await page.locator("#mdbook-sidebar-toggle").click();
    await page.locator("#mdbook-sidebar").getByRole("link", {name: /Architecture/}).waitFor();
    await page.goto(new URL("docs/architecture.html#one-frame-from-sender-to-receiver", base).href);
    assert.equal(await page.locator("#one-frame-from-sender-to-receiver").innerText(), "One frame, from sender to receiver");
    for (const art of ["components", "activity", "sequence"]) {
      const image = page.locator(`main img[src="images/shoal-${art}.svg"]`);
      assert.ok(await image.evaluate(node => node.complete && node.naturalWidth > 0), art);
    }
    await page.goto(new URL("docs/reconnect.html#first-result", base).href);
    const h = await page.locator("#first-result").boundingBox();
    const toolbar = await page.locator("#mdbook-menu-bar").boundingBox();
    assert.ok(h.y >= toolbar.y + toolbar.height, "deep link is visible below sticky bars");
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    const command = page.locator("#mdbook-content main pre").first();
    const copy = command.getByRole("button", {name: /copy/i});
    await copy.waitFor();
    await copy.scrollIntoViewIfNeeded();
    const hit = await copy.boundingBox();
    const code = await command.locator("code").boundingBox();
    assert.ok(hit.width >= 44 && hit.height >= 44 && code.x + code.width <= hit.x);
    if (width < 500) await copy.tap();
    else {
      await copy.focus();
      await page.keyboard.press("Enter");
    }
    const feedback = copy.getByText("Copied!", {exact: true});
    await feedback.waitFor();
    const tip = await feedback.boundingBox();
    assert.ok(tip.x >= 0 && tip.x + tip.width <= width, "copy feedback stays on-screen");
    assert.ok(Math.abs(tip.x + tip.width - hit.x - hit.width) <= 2, "copy feedback hugs the button");
    assert.equal((await page.evaluate(() => navigator.clipboard.readText())).trim(),
      "cargo run --release --locked -p shoal-sim --bin reconnect");
    await page.close();
  }
}

async function checkRustdoc(browser) {
  const page = await browser.newPage({viewport: {width: 1280, height: 900}});
  const api = new URL("rustdoc/", base).href;
  await page.goto(api);
  const reference = page.frameLocator('iframe[name="shoal-rustdoc"]');
  await reference.getByRole("heading", {level: 1, name: /Crate shoal_\s*sim/}).waitFor();
  assert.equal(await reference.locator("html").getAttribute("data-theme"), "ayu");
  const shell = await page.locator("body").evaluate(el => getComputedStyle(el).backgroundColor);
  assert.equal(await reference.locator("body").evaluate(el => getComputedStyle(el).backgroundColor),
    shell, "embedded Ayu uses the site background");
  await page.getByRole("navigation", {name: "Rust crates"}).getByRole("link", {name: "shoal-protocol"}).click();
  await reference.getByRole("heading", {level: 1, name: /Crate shoal_\s*protocol/}).waitFor();
  assert.equal(page.url(), api, "switching crates stays under the shared header");
  await page.goto(new URL("rustdoc/shoal_sim/struct.Run.html", base).href);
  const sidebar = page.locator("nav.sidebar");
  assert.ok(await sidebar.getByRole("link", {name: "Fields", exact: true}).isVisible());
  await sidebar.getByRole("link", {name: "shoal_protocol", exact: true}).click();
  assert.equal(new URL(page.url()).pathname.split("/").at(-2), "shoal_protocol");
  await page.getByRole("link", {name: "API", exact: true}).click();
  assert.ok(await page.getByRole("navigation", {name: "Rust crates"}).isVisible());
  await page.close();

  const phone = await browser.newPage({viewport: {width: 390, height: 844}, isMobile: true, hasTouch: true});
  await phone.goto(new URL("rustdoc/shoal_sim/struct.Run.html", base).href);
  await phone.locator(".sidebar-menu-toggle").click();
  await phone.locator("nav.sidebar").getByRole("link", {name: "shoal_vehicle", exact: true}).click();
  assert.equal(new URL(phone.url()).pathname.split("/").at(-2), "shoal_vehicle");
  await phone.close();
}

async function checkHandoff(browser) {
  const page = await browser.newPage({viewport: {width: 1440, height: 900}});
  const nav = page.getByRole("navigation", {name: "Replay renderers"});
  await page.goto(new URL("reconnect-viewer.html?t=1200", base).href);
  await page.locator("#clock").filter({hasText: "20:00"}).waitFor({state: "attached"});
  await nav.getByRole("link", {name: "Bevy"}).click();
  assert.equal(new URL(page.url()).searchParams.get("t"), "1200");
  await page.locator(".react-replay-actions time").filter({hasText: "20:00"}).waitFor({timeout: 60000});
  await page.getByRole("button", {name: "Jump to event"}).click();
  await page.getByRole("menuitem", {name: "Reconnect 40:00"}).click();
  await nav.getByRole("link", {name: "Rerun"}).click();
  assert.equal(new URL(page.url()).searchParams.get("t"), "2400");
  await page.locator("#status").filter({hasText: "Paired replay ready"}).waitFor({timeout: 60000});
  await nav.getByRole("link", {name: "JavaScript"}).click();
  assert.equal(new URL(page.url()).searchParams.get("t"), "2400");
  await page.locator("#clock").filter({hasText: "40:00"}).waitFor({state: "attached"});
  await page.close();
}

async function swipe(page, selector, direction) {
  const target = page.locator(selector).first();
  await target.scrollIntoViewIfNeeded();
  const box = await target.boundingBox();
  const y = Math.round(box.y + Math.min(box.height / 2, 50));
  const left = Math.max(30, Math.round(box.x + 8));
  const right = Math.min(360, Math.round(box.x + box.width - 8));
  const [start, finish] = direction === "left" ? [right, left] : [left, right];
  const cdp = await page.context().newCDPSession(page);
  const send = (type, x) => cdp.send("Input.dispatchTouchEvent", {
    type, touchPoints: x === undefined ? [] : [{x, y, id: 1}],
  });
  await send("touchStart", start);
  for (let n = 1; n <= 5; n += 1) {
    await send("touchMove", Math.round(start + (finish - start) * n / 5));
  }
  await send("touchEnd");
  await cdp.detach();
}

async function checkPageTurns(browser) {
  const moves = [
    ["docs/", "left", "docs/overview.html"],
    ["docs/overview.html", "right", "docs/index.html"],
    ["docs/scenario.html", "left", "docs/results.html"],
    ["docs/results.html", "right", "docs/scenario.html"],
    ["docs/passive-plume.html", "left", "rustdoc/"],
    ["rustdoc/", "right", "docs/passive-plume.html"],
    ["rustdoc/", "left", ""],
    ["", "right", "rustdoc/"],
    ["", "left", "reconnect-viewer.html"],
    ["reconnect-viewer.html", "right", ""],
    ["reconnect-viewer.html", "left", "bevy-replay.html"],
    ["bevy-replay.html", "right", "reconnect-viewer.html"],
  ];
  const phone = await browser.newPage({viewport: {width: 390, height: 844}, isMobile: true, hasTouch: true});
  const desktop = await browser.newPage({viewport: {width: 1440, height: 900}});
  for (const page of [phone, desktop]) {
    // Test the input events themselves separately from graphics initialization.
    await page.route("**/*.wasm", (route) => route.abort());
    for (const [from, direction, to] of moves) {
      await page.goto(new URL(from, base).href);
      const expected = page.waitForURL(new URL(to, base).href);
      if (page === phone) {
        await swipe(page, from.startsWith("docs/") ? "#mdbook-content main h1" : "h1", direction);
      } else {
        await page.keyboard.press(direction === "left" ? "ArrowRight" : "ArrowLeft");
      }
      await expected;
    }
  }
  await phone.goto(new URL("reconnect-viewer.html", base).href);
  await swipe(phone, "#partition canvas", "left");
  assert.equal(phone.url(), new URL("reconnect-viewer.html", base).href);
  await swipe(phone, ".replay-range:visible, #scrub:visible", "left");
  assert.equal(phone.url(), new URL("reconnect-viewer.html", base).href);
  await phone.goto(new URL("bevy-replay.html", base).href);
  await swipe(phone, "#bevy-canvas", "right");
  assert.equal(phone.url(), new URL("bevy-replay.html", base).href);
  await phone.goto(new URL("docs/scenario.html", base).href);
  await swipe(phone, "table", "left");
  assert.equal(phone.url(), new URL("docs/scenario.html", base).href);
  await phone.close();
  await desktop.close();
}

async function main() {
  const browser = await chromium.launch({
    executablePath: process.env.SHOAL_CHROMIUM,
    args: ["--enable-unsafe-swiftshader", "--use-gl=angle", "--use-angle=swiftshader"],
  });
  try {
    await checkBounds(browser);
    console.log("Rail geometry and active tabs passed at all four widths.");
    await checkReaderContents(browser);
    await checkRustdoc(browser);
    console.log("Generated Rustdoc keeps its native item links and crate switching.");
    await checkPageTurns(browser);
    console.log("Real touch swipes match desktop arrows and skip canvas, slider, and tables.");
    await checkHandoff(browser);
    console.log("Section rails, Rustdoc navigation, and renderer clock handoff passed.");
  } finally {
    await browser.close();
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});

async function checkPhoneContentsDrawer(browser) {
  for (const width of [320, 390, 412, 619]) {
    const page = await browser.newPage({viewport: {width, height: 800}, isMobile: true, hasTouch: true, reducedMotion: "reduce"});
    await page.goto(new URL("docs/", base).href);
    const header = page.locator("header.docs-chrome");
    const wrapper = page.locator("#mdbook-page-wrapper");
    const toolbar = page.locator("#mdbook-menu-bar");
    const toggle = page.locator("#mdbook-sidebar-toggle");
    const sidebar = page.locator("#mdbook-sidebar");
    const before = await wrapper.boundingBox();
    await toggle.tap();
    await page.waitForFunction(() => document.querySelector("#mdbook-sidebar-toggle").getAttribute("aria-expanded") === "true");
    await page.evaluate(async () => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const moving = ["#mdbook-page-wrapper", "#mdbook-sidebar"].flatMap(id => document.querySelector(id).getAnimations());
      await Promise.allSettled(moving.map(animation => animation.finished));
    });
    const after = await wrapper.boundingBox();
    const drawer = await sidebar.boundingBox();
    const bar = await toolbar.boundingBox();
    assert.equal(after.x, before.x, `opening must not move the page at ${width}px`);
    assert.equal(after.width, before.width);
    assert.equal((await header.boundingBox()).x, 0, "shared header remains fixed");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    assert.ok(drawer.y >= bar.y + bar.height - 1, "contents opens below the toolbar");
    assert.ok(drawer.width <= width - 47, "drawer fits on the phone");
    assert.equal(await page.locator("#mdbook-sidebar-resize-handle").isVisible(), false);
    await toggle.tap();
    assert.equal(await toggle.getAttribute("aria-expanded"), "false", "toolbar can close the drawer");
    await toggle.tap();
    await sidebar.getByRole("link", {name: /Architecture/}).tap();
    await page.waitForURL("**/architecture.html");
    assert.equal(await toggle.getAttribute("aria-expanded"), "false", "following a chapter closes the drawer");
    assert.equal((await wrapper.boundingBox()).x, 0);
    await page.close();
  }
}
