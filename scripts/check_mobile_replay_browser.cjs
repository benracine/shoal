"use strict";

// Serve site/dist and point SHOAL_PUBLIC_PREVIEW at it before running this.
const assert = require("node:assert/strict");
const {chromium} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";
const route = new URL("reconnect-viewer.html", base);
const ready = (page) => page.waitForFunction(() => Boolean(window.shoalReplay));
const score = (page, mode, field) => page.locator(`[data-mobile-score="${mode} ${field}"]`);

async function mobile(browser, width, fallback = false) {
  const page = await browser.newPage({
    viewport: {width, height: 700}, isMobile: true, hasTouch: true, reducedMotion: "reduce",
  });
  try {
    if (fallback) await page.route("**/reconnect-controls.js", (request) => request.abort());
    await page.goto(route.href);
    await ready(page);
    if (!fallback) await page.locator(".react-replay-controls").waitFor();
    const controls = page.getByRole("region", {name: "Playback"});
    const canvas = page.locator("#partition canvas");
    const seek = controls.getByRole("button", {name: "Reconnect · 40:00"});
    const play = controls.getByRole("button", {name: "Play", exact: true});
    const before = await canvas.boundingBox();
    assert.ok(before.y < 490 && before.height >= 230, `Usable scene at ${width}px: ${JSON.stringify(before)}`);
    assert.ok((await seek.boundingBox()).y < before.y, "event controls precede scene");
    assert.ok((await play.boundingBox()).y < before.y, "Play precedes scene");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);

    await seek.tap();
    const after = await canvas.boundingBox();
    assert.ok(Math.abs(after.y - before.y) < 4, `seeking must leave the scene in place at ${width}px`);
    assert.equal(await page.evaluate(() => scrollY), 0, "no scroll after seeking");
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
    assert.equal(await score(page, "partition", "recovery").textContent(), "Waiting");
    assert.equal(await score(page, "independent", "recovery").textContent(), "Already there");
    assert.equal(await score(page, "partition", "missing").textContent(), "0/3");
    assert.match(await score(page, "independent", "error").textContent(), /^\d+\.\d+ km$/);
    assert.ok(!(await page.locator(".mobile-scores").getAttribute("aria-live")));

    const chooser = fallback
      ? page.getByRole("button", {name: "Scattered loss", exact: true})
      : page.getByRole("tab", {name: "Scattered loss"});
    await chooser.tap();
    assert.equal(await canvas.isVisible(), false, "only selected canvas is visible");
    assert.equal(await page.locator("#independent canvas").isVisible(), true);
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
    assert.equal(await score(page, "partition", "recovery").textContent(), "Waiting");
    await play.tap();
    await controls.getByRole("button", {name: "Pause", exact: true}).tap();
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().playing), false);
    assert.ok(await page.evaluate(() => window.shoalReplay.snapshot().second) >= 2400);
    const slider = controls.getByRole("slider");
    await slider.focus();
    await page.keyboard.press("ArrowRight");
    assert.equal(page.url(), route.href, "slider arrows don't turn pages");

    await page.goto(new URL("?t=2400", route).href);
    await ready(page);
    assert.equal(await score(page, "independent", "recovery").textContent(), "Already there");
    await page.getByRole("navigation", {name: "Replay renderers"}).getByRole("link", {name: "Rerun"}).tap();
    await page.waitForURL(new URL("?t=2400", base).href);
    await page.goto(route.href);
    await ready(page);
    const scene = await page.locator("#partition canvas").boundingBox();
    const y = Math.floor(scene.y + 35);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Input.dispatchTouchEvent", {type: "touchStart", touchPoints: [{x: 260, y}]});
    for (const x of [230, 190, 150, 110]) {
      await cdp.send("Input.dispatchTouchEvent", {type: "touchMove", touchPoints: [{x, y}]});
    }
    await cdp.send("Input.dispatchTouchEvent", {type: "touchEnd", touchPoints: []});
    await cdp.detach();
    assert.equal(page.url(), route.href, "canvas swipes don't turn pages");

    console.log(`Mobile ${width}px${fallback ? " native fallback" : ""}: scene at ${Math.round(before.y)}px, touch and saved clock OK`);
  } finally {
    await page.close();
  }
}

async function main() {
  const browser = await chromium.launch({executablePath: process.env.SHOAL_CHROMIUM});
  try {
    for (const width of [320, 390, 412]) await mobile(browser, width);
    await mobile(browser, 320, true);
    const page = await browser.newPage({viewport: {width: 1440, height: 900}});
    await page.goto(new URL("?t=2400", route).href);
    await ready(page);
    const left = await page.locator("#partition canvas").boundingBox();
    const right = await page.locator("#independent canvas").boundingBox();
    const controls = await page.getByRole("region", {name: "Playback"}).boundingBox();
    assert.ok(left.x < right.x && left.y === right.y && controls.y >= left.y + left.height);
    assert.equal(await page.locator(".mobile-scores").isVisible(), false);
    assert.equal(await page.locator("#independent [data-recovery]").textContent(), "Already there");
    console.log("Desktop comparison and existing playback position OK");
  } finally {
    await browser.close();
  }
}
main().catch((error) => { console.error(error); process.exitCode = 1; });
