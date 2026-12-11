"use strict";

// Point SHOAL_PUBLIC_PREVIEW at an HTTP server serving the complete site/dist.
const assert = require("node:assert/strict");
const {chromium, devices} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";

async function pairedPage(browser, settings) {
  const page = await browser.newPage(settings);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  // Observe the real viewer's in-browser state without changing production code.
  await page.route("**/vendor/web-viewer/index.js", (route) => route.fulfill({
    contentType: "text/javascript",
    body: `
      import {WebViewer as ActualViewer} from "./index.js?test-state-probe";
      export class WebViewer extends ActualViewer {
        constructor() { super(); window.pairedRerunTestViewer = this; }
      }
    `,
  }));
  await page.goto(new URL("?t=2400", base).href);
  await page.getByText("Paired replay ready. Both maps share the same clock.").waitFor({timeout: 60000});
  const state = await page.evaluate(() => window.pairedRerunTestViewer.getState());
  assert.equal(state.recordings.length, 1, "one recording, not independently controlled viewers");
  assert.equal(String(state.recordings[0].currentTime.time), "2400000000000");
  assert.equal(state.recordings[0].playState, "paused");
  const names = state.views.map(({name}) => name);
  for (const label of ["Fleet split", "Scattered loss", "West mean plume error (m), when estimated",
    "West estimates within 1.5 km (of 3)"]) assert.ok(names.includes(label), label);

  for (const [label, seconds] of [["Plume moves · 20:00", 1200], ["Contact can return · 40:00", 2400], ["Start · 00:00", 0]]) {
    await page.getByRole("button", {name: label, exact: true}).click();
    await page.locator("#status").filter({hasText: label}).waitFor();
    const time = await page.evaluate(async () => {
      const {recordings} = await window.pairedRerunTestViewer.getState();
      return [recordings[0].currentTime.timeline, String(recordings[0].currentTime.time), recordings[0].playState];
    });
    assert.deepEqual(time, ["elapsed", String(BigInt(seconds) * 1_000_000_000n), "paused"]);
  }
  assert.equal(await page.locator("#viewer canvas").isVisible(), true);
  assert.deepEqual(errors, []);
  if (process.env.SHOAL_PAIRED_SCREENSHOT && !settings.isMobile) {
    await page.locator("#viewer").screenshot({path: process.env.SHOAL_PAIRED_SCREENSHOT});
  }

  await page.getByText("Recordings and downloads", {exact: true}).click();
  await page.getByRole("link", {name: "Open the 12-glider reference replay"}).click();
  await page.getByText("Reference replay ready.", {exact: false}).waitFor({timeout: 60000});
  const reference = await page.evaluate(() => window.pairedRerunTestViewer.getState());
  assert.ok(reference.views.some(({name}) => name === "Ocean"), "baseline blueprint remains available");
  assert.equal(await page.locator("#replay-jumps").isVisible(), false);
  assert.equal(await page.locator(".renderer-tabs").isVisible(), false);
  assert.match(await page.locator("#replay-intro").textContent(), /does not line up/);
  assert.equal(await page.getByRole("link", {name: "Open the separate reconnect replay at 00:00"}).getAttribute("href"), "./?t=0");
  await page.close();
}

async function main() {
  const browser = await chromium.launch({
    executablePath: process.env.SHOAL_CHROMIUM,
    args: ["--enable-unsafe-swiftshader", "--use-gl=angle", "--use-angle=swiftshader", "--disable-blink-features=WebGPU"],
  });
  try {
    await pairedPage(browser, {viewport: {width: 1440, height: 1000}});
    console.log("paired Rerun, exact jump times, and reference replay: desktop OK");
    await pairedPage(browser, devices["Pixel 7"]);
    console.log("paired Rerun, exact jump times, and reference replay: mobile emulation OK");
  } finally {
    await browser.close();
  }
}
main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
