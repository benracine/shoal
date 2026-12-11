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
    if (fallback) await page.route(/\/reconnect-controls(?:-[0-9a-f]{16})?\.js$/, (request) => request.abort());
    await page.goto(route.href);
    await ready(page);
    if (!fallback) {
      await page.locator(".react-replay-controls").waitFor();
      assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().camera), "top");
    }
    const controls = page.getByRole("region", {name: "Playback"});
    const canvas = page.locator("#partition canvas");
    const seek = fallback ? controls.locator("#jump")
      : controls.getByRole("button", {name: "Jump to event"});
    const play = controls.getByRole("button", {name: "Play", exact: true});
    const before = await canvas.boundingBox();
    assert.ok(before.y < 505 && before.height >= 230, `Usable scene at ${width}px: ${JSON.stringify(before)}`);
    assert.ok((await seek.boundingBox()).y < before.y, "event controls precede scene");
    assert.ok((await play.boundingBox()).y < before.y, "Play precedes scene");
    const scrub = await controls.getByRole("slider").boundingBox();
    assert.ok(scrub && scrub.y + scrub.height <= before.y, "the shared seek bar stays above the scene");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);

    if (fallback) await seek.selectOption("2400");
    else {
      await seek.tap();
      await page.getByRole("menuitem", {name: "Reconnect 40:00"}).tap();
      await page.getByRole("menu").waitFor({state: "hidden"});
      assert.equal(await controls.locator(".replay-mark").count(), 4);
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

    const chooser = page.getByRole("button", {name: "Scattered loss", exact: true});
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

async function precisionReview(page, route) {
  await page.goto(new URL("?t=2400", route).href);
  await page.locator(".react-replay-actions").waitFor();
  assert.equal(await page.locator("#react-controls, #react-recording-tabs").count(), 0);
  const replay = () => page.evaluate(() => window.shoalReplay.snapshot());
  await page.locator(".replay-tools summary").click();
  const speed = page.getByLabel("Playback speed", {exact: true});
  await speed.selectOption("1");
  const play = page.getByRole("button", {name: "Play", exact: true});
  await play.click();
  await page.waitForFunction(() => window.shoalReplay.snapshot().second >= 2401, null, {timeout: 2400});
  await page.getByRole("button", {name: "Pause", exact: true}).click();
  assert.ok((await replay()).second < 2404, "1× follows elapsed wall time");
  assert.equal((await replay()).rate, 1);
  assert.match(await page.locator(".sample-time").textContent(), /40:00/, "score uses the most recent recorded ten-second interval");
  await page.getByRole("button", {name: "+10 s sample"}).click();
  assert.equal((await replay()).second, 2410);
  await page.locator(".react-replay-controls").focus();
  await page.keyboard.press("]");
  assert.equal((await replay()).second, 2420);
  await page.keyboard.press("l");
  assert.equal((await replay()).second, 2430);
  await page.getByText("Inspect the recorded sample at 40:30").click();
  await page.getByText(/E1 → W1: 3; E1 → W2: 3; E1 → W3: 3/).waitFor();
  await page.getByText("Not recorded in this replay.", {exact: true}).waitFor();
  await page.getByLabel("Glider", {exact: true}).selectOption("4");
  await page.getByText("E2 position", {exact: true}).waitFor();
  await page.getByText(/Included: W1, W2, W3/).waitFor();

  const recording = page.getByRole("button", {name: "Scattered loss", exact: true});
  assert.match(await recording.getAttribute("aria-controls"), /(?:independent|bevy-scene) recorded-details/);
  await recording.click();
  await page.getByRole("button", {name: "Orbit", exact: true}).click();
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.getByRole("button", {name: "Copy moment link"}).click();
  const copied = new URL(await page.evaluate(() => navigator.clipboard.readText()));
  assert.equal(copied.searchParams.get("t"), "2430");
  assert.equal(copied.searchParams.get("camera"), "orbit");
  assert.equal(copied.searchParams.get("recording"), "independent");
  assert.equal(copied.searchParams.get("rate"), "1");
  assert.ok(copied.searchParams.get("orbit"));
  const regularWidth = (await page.getByRole("main").boundingBox()).width;
  await page.getByRole("button", {name: "Present", exact: true}).click();
  assert.ok(await page.locator("body[data-replay-presenting]").count());
  assert.ok((await page.getByRole("main").boundingBox()).width > regularWidth,
    "presentation takes over the navigation rail instead of fitting inside it");
  await page.keyboard.press("Escape");
  assert.equal(await page.locator("body[data-replay-presenting]").count(), 0);

  await page.goto(copied.href);
  await page.locator(".react-replay-actions").waitFor();
  assert.equal((await replay()).mobile, "independent");
  assert.equal((await replay()).camera, "orbit");
  assert.equal((await replay()).second, 2430);
  await page.getByRole("button", {name: "Jump to event"}).click();
  await page.getByRole("menuitem", {name: "End 60:00"}).click();
  await page.getByRole("button", {name: "Replay", exact: true}).click();
  assert.ok((await replay()).second < 10);
  await page.getByRole("button", {name: "Pause", exact: true}).click();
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
      await page.waitForURL(url => url.pathname.endsWith("bevy-replay.html") && url.searchParams.get("t") === "2400");
      await page.waitForFunction(() => window.shoalReplay?.snapshot().second === 2400
        || document.getElementById("bevy-status")?.hasAttribute("data-error"), null, {timeout: 28000});
      if (await page.locator("#bevy-status").getAttribute("data-error") !== null) {
        if (process.env.SHOAL_REQUIRE_BEVY) throw new Error("The Bevy renderer could not start");
        console.log("Bevy runtime not available in this browser; shared UI verified in the JavaScript player");
      } else {
        const bevyCanvas = await page.locator("#bevy-canvas").boundingBox();
        assert.ok((await page.getByRole("region", {name: "Playback"}).boundingBox()).y < bevyCanvas.y);
        assert.equal(await score(page, "partition", "error").textContent(), "3.92 km");
        assert.equal(await score(page, "independent", "error").textContent(), "0.11 km");
        await page.getByRole("button", {name: "Scattered loss", exact: true}).click();
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().mobile), "independent");
        assert.equal(await score(page, "partition", "error").textContent(), "3.92 km");
        await page.getByRole("button", {name: "Jump to event"}).click();
        await page.getByRole("menuitem", {name: "Plume moves 20:00"}).click();
        assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 1200);
        console.log("Real Bevy: both scores, clock handoff, shared event menu and recording tabs OK");
      }
      let unblock;
      const gate = new Promise(resolve => { unblock = resolve; });
      await page.route("**/bevy-runtime/shoal_bevy_preview.js", async route => {
        await gate;
        await route.abort();
      });
      await page.goto(new URL("bevy-replay.html?t=1200&recording=independent&camera=top", base).href, {waitUntil: "commit"});
      const fallback = page.getByRole("link", {name: "Open the JavaScript replay at this time"});
      try {
        await page.getByText("Loading the Bevy renderer…", {exact: true}).waitFor();
        await fallback.waitFor();
        const target = new URL(await fallback.getAttribute("href"), base);
        assert.equal(target.searchParams.get("t"), "1200");
        assert.equal(target.searchParams.get("recording"), "independent");
        assert.equal(target.searchParams.get("camera"), "top");
      } finally {
        unblock();
      }
      await page.getByText("Bevy couldn’t start in this browser.", {exact: true}).waitFor();
      await fallback.click();
      await page.waitForURL(url => url.pathname.endsWith("reconnect-viewer.html") && url.searchParams.get("t") === "1200");
    }
    await precisionReview(page, route);
    console.log("Desktop controls and precision tools: real-time rate, step, recorded data, presentation and copied state OK");
  } finally {
    await browser.close();
  }
}
main().catch((error) => { console.error(error); process.exitCode = 1; });
