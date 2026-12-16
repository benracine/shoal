"use strict";

// Serve the built site and set SHOAL_PUBLIC_PREVIEW. SHOAL_CAPTURE_DIR optionally
// writes the original two replay canvases for the static 40:00 image.
const assert = require("node:assert/strict");
const path = require("node:path");
const {chromium} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";

async function coldLanding(browser, width, height) {
  const phone = width < 500;
  const page = await browser.newPage({viewport: {width, height}, deviceScaleFactor: 1,
    hasTouch: phone, isMobile: phone});
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Network.enable");
  await cdp.send("Network.setCacheDisabled", {cacheDisabled: true});
  await cdp.send("Network.emulateNetworkConditions", {
    offline: false, latency: 180, downloadThroughput: 50_000, uploadThroughput: 25_000,
  });
  const fetched = [];
  const engine = /ridge-study\.json|vendor\/web-viewer|bevy-runtime|\.(?:wasm|rrd)(?:\?|$)/;
  page.on("request", request => fetched.push(request.url()));
  await page.goto(base);
  const ridge = page.getByRole("link", {name: "Watch the ridge replay", exact: true});
  const whale = page.getByRole("link", {name: "Watch the two runs", exact: true});
  const featured = (await whale.count()) ? whale : ridge;
  if (await featured.count()) {
    const href = (await whale.count()) ? "./whale-watch.html" : "./ridge.html?moment=relay";
    assert.equal(await featured.getAttribute("href"), href);
    const bounds = await featured.boundingBox();
    assert.ok(bounds && bounds.y + bounds.height <= height, `Ridge CTA below the fold at ${width}`);
    assert.equal(await page.locator("#earlier-experiments").getAttribute("open"), null);
    assert.ok(!fetched.some(url => engine.test(url)), "ridge must not load the engine or telemetry until chosen");
    await page.locator("#earlier-experiments > summary").click();
  }
  const still = page.locator(".replay-still img");
  await still.evaluate(img => img.decode());
  const hero = page.getByRole("link", {name: "Watch the comparison", exact: true});
  assert.equal(await hero.getAttribute("href"), "./reconnect-viewer.html?t=2400");
  const bounds = await hero.boundingBox();
  assert.ok(bounds && ((await featured.count()) > 0 || bounds.y + bounds.height <= height), `CTA below the fold at ${width}`);
  assert.ok(await page.getByText("3.92 km", {exact: true}).isVisible());
  assert.ok(await page.getByText("0.11 km", {exact: true}).isVisible());
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
  assert.equal(await page.locator("#interactive-replay").getAttribute("open"), null);
  assert.ok(!fetched.some(url => engine.test(url)), "cold landing must not fetch an engine/recording");
  const timing = await still.evaluate(img => Math.round(performance.getEntriesByName(img.currentSrc)[0].responseEnd));
  console.log(`${width}×${height}: still received at ${timing} ms; no engine or recording fetched`);

  // This failure substitutes for a renderer unavailable on the current device.
  await page.route("**/vendor/web-viewer/index.js", route => route.abort());
  await page.getByText("Open the paired replay in Rerun", {exact: true}).click();
  await page.getByText(/This browser could not start the replay/).waitFor();
  assert.ok(fetched.some(url => engine.test(url)), "explicit open must start the Rerun loader");
  assert.ok(await hero.isVisible(), "comparison stays available if Rerun cannot start");
  if (phone) await hero.tap();
  else await hero.click();
  await page.waitForURL(new URL("reconnect-viewer.html?t=2400", base).href);
  await page.locator("#clock").filter({hasText: "40:00"}).waitFor({state: "attached"});
  for (const [mode, score, recovery] of [["partition", "3.92 km", "Not recovered yet"], ["independent", "0.11 km", "Already recovered"]]) {
    const error = phone ? page.locator(`[data-mobile-score="${mode} error"]`) : page.locator(`#${mode} [data-error]`);
    const state = phone ? page.locator(`[data-mobile-score="${mode} recovery"]`) : page.locator(`#${mode} [data-recovery]`);
    assert.equal(await error.textContent(), score);
    assert.equal(await state.textContent(), recovery);
    assert.ok(await error.isVisible(), "both measured errors are visible at the CTA's time");
  }
  assert.equal(await page.evaluate(() => window.shoalReplay.snapshot().second), 2400);
  await page.close();
}

async function capture(browser, folder) {
  const page = await browser.newPage({viewport: {width: 1440, height: 900}, deviceScaleFactor: 1});
  await page.goto(new URL("reconnect-viewer.html?t=2400", base).href);
  for (const [mode, score] of [["partition", "3.92 km"], ["independent", "0.11 km"]]) {
    const panel = page.locator("#" + mode);
    await panel.getByText(score, {exact: true}).waitFor();
    await panel.locator("canvas").screenshot({path: path.join(folder, mode + ".png")});
  }
  assert.match(await page.locator("#clock").textContent(), /^40:00/);
  await page.close();
}

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.SHOAL_CHROMIUM,
    args: ["--disable-gpu", "--disable-webgl", "--disable-blink-features=WebGPU"],
  });
  try {
    if (process.env.SHOAL_CAPTURE_DIR) await capture(browser, process.env.SHOAL_CAPTURE_DIR);
    else {
      for (const [width, height] of [[320, 700], [390, 844], [412, 850], [1440, 900]]) {
        await coldLanding(browser, width, height);
      }
    }
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
