"use strict";

// Start shoal-lab before running this test. See the crate README.
const assert = require("node:assert/strict");
const {readFile} = require("node:fs/promises");
const {chromium, devices} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_LAB_URL || "http://127.0.0.1:8787";

async function testStarter(browser, device, settings) {
  const page = await browser.newPage({...settings, acceptDownloads: true});
  const batchPosts = [];
  page.on("request", (request) => {
    if (request.method() === "POST" && new URL(request.url()).pathname === "/api/runs") {
      batchPosts.push(request.postDataJSON());
    }
  });
  try {
    await page.goto(`${base}/?preset=interview`);
    await page.getByRole("complementary", {name: "Walkthrough starter"}).waitFor();
    await page.getByText("8 runs", {exact: true}).waitFor();
    assert.equal(batchPosts.length, 0, "cold starter link does not submit any batch");

    const input = page.getByLabel("Seeds", {exact: true});
    const reset = page.getByRole("button", {name: "Reset starter"});
    await input.fill("9");
    await reset.click();
    assert.equal(await input.inputValue(), "1, 2");
    assert.equal(batchPosts.length, 0, "reset does not submit any batch");

    const start = performance.now();
    await page.getByRole("button", {name: "Run batch"}).click();
    await page.getByText("Completed 8 runs.", {exact: true}).waitFor();
    const elapsed = performance.now() - start;
    assert.deepEqual(batchPosts, [{
      preset: "quick", seeds: [1, 2], loss_percent: [0, 30],
      strategies: ["freshest_first", "value_per_byte"],
    }]);
    assert.equal(await page.locator("#runs tr").count(), 8);
    assert.equal(await page.locator("#groups tr").count(), 4);
    const downloadEvent = page.waitForEvent("download");
    await page.getByRole("button", {name: "Download CSV"}).click();
    const download = await downloadEvent;
    const lines = (await readFile(await download.path(), "utf8")).trim().split("\n");
    assert.equal(download.suggestedFilename(), "shoal-scenarios.csv");
    assert.match(lines[0], /digest,median_error_m/);
    assert.equal(lines.length, 9);

    await input.fill("3, 4");
    await page.getByRole("button", {name: "Run batch"}).click();
    await page.getByText("Completed 8 runs.", {exact: true}).waitFor();
    const jobUrl = page.url();
    assert.equal(new URL(jobUrl).searchParams.get("preset"), "interview");
    assert.match(new URL(jobUrl).searchParams.get("run"), /^[a-f0-9]+-\d+$/);
    await page.reload();
    await page.getByText("Completed 8 runs.", {exact: true}).waitFor();
    assert.equal(page.url(), jobUrl);
    assert.equal(await input.inputValue(), "3, 4", "existing job overrides starter inputs");
    assert.equal(batchPosts.length, 2, "reload does not submit a batch");
    await reset.click();
    assert.equal(await input.inputValue(), "1, 2");
    assert.equal(page.url(), jobUrl, "reset leaves existing run reachable");
    assert.equal(await page.locator("#runs tr").count(), 8, "reset leaves results visible");

    await page.goto(`${base}/?preset=interview&run=0-1`);
    await page.getByText("This run is no longer available.", {exact: true}).waitFor();
    assert.equal(await input.inputValue(), "1, 2", "expired run falls back to starter inputs");
    assert.equal(batchPosts.length, 2, "expired run does not start new work");
    console.log(`${device}: eight-run walkthrough completed in ${Math.round(elapsed)} ms`);
  } finally {
    await page.close();
  }
}


async function testPublic(browser, publicUrl) {
  const site = new URL(publicUrl);
  const page = await browser.newPage({viewport: {width: 1280, height: 900}});
  try {
    assert.equal((await page.goto(site.href)).status(), 200);
    await page.getByRole("link", {name: "Shoal in five minutes", exact: true}).click();
    await page.waitForURL(new URL("docs/walkthrough.html", site).href);
    await page.getByRole("heading", {name: "Shoal in five minutes", exact: true}).waitFor();
    await page.getByText(/within 42 m of each other/).waitFor();
    const local = page.getByRole("link", {name: "Open Scenario Lab", exact: true});
    assert.equal(await local.getAttribute("href"), "http://127.0.0.1:8787/?preset=interview");
    await page.getByRole("link", {name: "Open the 3D replay at 40:00"}).click();
    await page.waitForURL(new URL("reconnect-viewer.html?t=2400", site).href);
    await page.locator("#clock").filter({hasText: /^40:00 \/ 60:00$/}).waitFor({state: "attached"});
    await page.locator("#partition").getByText("Not recovered yet", {exact: true}).waitFor();
    await page.locator("#independent").getByText("Already recovered", {exact: true}).waitFor();
    await page.goto(new URL("reconnect-viewer.html?t=bad", site).href);
    await page.locator("#clock").filter({hasText: /^00:00 \/ 60:00$/}).waitFor({state: "attached"});
    await page.goto(new URL("docs/walkthrough.html", site).href);
    await local.click();
    await page.waitForURL("http://127.0.0.1:8787/?preset=interview");
    await page.getByRole("complementary", {name: "Walkthrough starter"}).waitFor();
  } finally {
    await page.close();
  }
  const plain = await browser.newPage({javaScriptEnabled: false, viewport: {width: 390, height: 800}});
  try {
    await plain.goto(new URL("docs/walkthrough.html", site).href);
    await plain.getByRole("heading", {name: /Dead-Reckoning Drift/}).waitFor();
    await plain.getByRole("heading", {name: /Network Partition vs\. Independent Loss/}).waitFor();
  } finally {
    await plain.close();
  }
  console.log("Public walkthrough, both answers, replay bookmark, and same-device link pass.");
}
async function main() {
  const browser = await chromium.launch({
    executablePath: process.env.SHOAL_CHROMIUM,
    args: process.env.SHOAL_CHROMIUM ? ["--no-sandbox"] : [],
  });
  try {
    if (process.env.SHOAL_PUBLIC_PREVIEW) await testPublic(browser, process.env.SHOAL_PUBLIC_PREVIEW);
    await testStarter(browser, "desktop", {viewport: {width: 1280, height: 900}});
    await testStarter(browser, "Pixel 7", devices["Pixel 7"]);
    const page = await browser.newPage();
    await page.goto(base);
    await page.getByText("18 runs", {exact: true}).waitFor();
    assert.equal(await page.getByRole("button", {name: "Reset starter"}).isVisible(), false);
  } finally {
    await browser.close();
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
