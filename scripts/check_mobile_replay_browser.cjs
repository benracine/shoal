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
    const seek = fallback ? controls.locator("#jump")
      : controls.getByRole("button", {name: "Jump to event"});
    const play = controls.getByRole("button", {name: "Play", exact: true});
    const before = await canvas.boundingBox();
    assert.ok(before.y < 490 && before.height >= 230, `Usable scene at ${width}px: ${JSON.stringify(before)}`);
    assert.ok((await seek.boundingBox()).y < before.y, "event controls precede scene");
    assert.ok((await play.boundingBox()).y < before.y, "Play precedes scene");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);

    if (fallback) await seek.selectOption("2400");
    else {
      await seek.tap();
      await page.getByRole("menuitem", {name: "Reconnect 40:00"}).tap();
      await page.getByRole("menu").waitFor({state: "hidden"});
      assert.equal(await controls.locator(".replay-mark").count(), 3);
    }
    const after = await canvas.boundingBox();
    assert.ok(Math.abs(after.y - before.y) < 4, `seeking must leave the scene in place at ${width}px`);
    assert.equal(await page.evaluate(() => scrollY), 0, "no scroll after seeking");
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
    assert.equal(await score(page, "partition", "recovery").textContent(), "Not recovered yet");
    assert.equal(await score(page, "independent", "recovery").textContent(), "Already recovered");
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
    assert.equal(await score(page, "partition", "recovery").textContent(), "Not recovered yet");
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
    assert.equal(await score(page, "independent", "recovery").textContent(), "Already recovered");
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
    assert.ok(left.x < right.x && left.y === right.y && controls.y < left.y);
    assert.equal(await page.locator(".mobile-scores").isVisible(), false);
    assert.equal(await page.locator("#independent [data-recovery]").textContent(), "Already recovered");
    const legend = await page.locator(".scene-guide").boundingBox();
    assert.ok(legend.y - (left.y + left.height) < 100, "legend sits immediately beside the scene");
    await page.getByRole("button", {name: "Jump to event"}).press("Enter");
    const event = page.getByRole("menuitem", {name: "Reconnect 40:00"});
    await event.press("ArrowLeft");
    assert.equal(page.url(), new URL("?t=2400", route).href, "menu arrows don't turn pages");
    await event.press("Enter");
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
    await page.getByRole("button", {name: "Top", exact: true}).click();
    assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().camera), "top");
    const bevy = page.getByRole("navigation", {name: "Replay renderers"}).getByRole("link", {name: "Bevy"});
    if (await bevy.count()) {
      await bevy.click();
      await page.waitForURL(new URL("bevy-replay.html?t=2400", base).href);
      await page.waitForFunction(() => window.shoalReplay?.snapshot().second === 2400
        || document.getElementById("bevy-status")?.hasAttribute("data-error"), null, {timeout: 28000});
      if (await page.locator("#bevy-status").getAttribute("data-error") !== null) {
        if (process.env.SHOAL_REQUIRE_BEVY) throw new Error("The Bevy renderer could not start");
        console.log("Bevy runtime not available in this browser; shared UI verified in the JavaScript player");
      } else {
        const bevyCanvas = await page.locator("#bevy-canvas").boundingBox();
        assert.ok((await page.getByRole("region", {name: "Playback"}).boundingBox()).y < bevyCanvas.y);
        assert.equal(await score(page, "partition", "error").textContent(), "3.91 km");
        assert.equal(await score(page, "independent", "error").textContent(), "0.22 km");
        await page.getByRole("tab", {name: "Scattered loss"}).click();
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().mobile), "independent");
        assert.equal(await score(page, "partition", "error").textContent(), "3.91 km");
        await page.getByRole("button", {name: "Jump to event"}).click();
        await page.getByRole("menuitem", {name: "Plume moves 20:00"}).click();
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 1200);
        console.log("Real Bevy: both scores, clock handoff, shared event menu and recording tabs OK");
      }
      await page.route("**/bevy-runtime/shoal_bevy_preview.js", route => route.abort());
      await page.goto(new URL("bevy-replay.html?t=1200", base).href);
      const fallback = page.getByRole("link", {name: "Open the JavaScript replay at this time"});
      await fallback.waitFor();
      assert.equal(await fallback.getAttribute("href"), "./reconnect-viewer.html?t=1200");
    }
    console.log("Desktop controls above both scenes; keyboard menu, seek and camera work");
  } finally {
    await browser.close();
  }
}
main().catch((error) => { console.error(error); process.exitCode = 1; });
