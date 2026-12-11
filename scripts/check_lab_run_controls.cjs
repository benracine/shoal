"use strict";

// Start shoal-lab before running this test.
const assert = require("node:assert/strict");
const {chromium, devices} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_LAB_URL || "http://127.0.0.1:8787/";

async function runControls(browser, device, options) {
  const page = await browser.newPage(options);
  const posts = [];
  const deletes = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (request.method() === "POST" && path === "/api/runs") posts.push(request.postDataJSON());
    if (request.method() === "DELETE" && path.startsWith("/api/runs/")) deletes.push(path);
  });
  const press = (locator) => options.hasTouch ? locator.tap() : locator.click();
  try {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, "clipboard", {
        value: {writeText: async () => { throw new Error("clipboard unavailable"); }},
      });
    });
    await page.goto(new URL("?preset=interview", base).href);
    await page.getByText("8 runs", {exact: true}).waitFor();
    await press(page.getByRole("button", {name: "Copy settings URL"}));
    const settingsLink = page.getByRole("textbox", {name: "Settings URL"});
    const shared = new URL(await settingsLink.inputValue());
    assert.equal(shared.searchParams.get("settings"), "1");
    assert.equal(shared.searchParams.has("run"), false);

    await page.goto(shared.href);
    await page.getByText("8 runs", {exact: true}).waitFor();
    assert.equal(posts.length, 0, "settings and interview links only fill the form");
    await press(page.getByRole("button", {name: "Run batch"}));
    await page.getByText("Completed 8 runs.", {exact: true}).waitFor();
    assert.equal(await page.locator("#runs tr").count(), 8);
    assert.deepEqual(posts, [{
      preset: "quick", seeds: [1, 2], loss_percent: [0, 30],
      strategies: ["freshest_first", "value_per_byte"],
    }]);
    const prior = await page.getByRole("link", {name: "Reopen this local run"}).getAttribute("href");
    assert.equal(new URL(prior).searchParams.has("settings"), false);
    await page.goto(prior);
    await page.getByText("Completed 8 runs.", {exact: true}).waitFor();
    assert.equal(posts.length, 1);
    await page.getByLabel("Seeds", {exact: true}).fill("1, 2, 3, 4, 5, 6, 7, 8");
    await page.getByLabel("Packet loss (%)", {exact: true}).fill("0, 30, 60");

    await press(page.getByRole("button", {name: "Run batch"}));
    await press(page.getByRole("button", {name: "Cancel batch"}));
    await page.getByText("Batch cancelled. No partial results were saved.", {exact: true}).waitFor();
    assert.equal(deletes.length, 1);
    assert.equal(await page.getByRole("heading", {name: "Compare results"}).isVisible(), false);
    await page.reload();
    await page.getByText("Batch cancelled. No partial results were saved.", {exact: true}).waitFor();

    shared.searchParams.set("length", "constructor");
    await page.goto(shared.href);
    await page.getByText("Choose a known run length.", {exact: true}).waitFor();
    assert.equal(posts.length, 2, "malformed settings never start work");
    console.log(`${device}: eight-run preset, copy/reopen URLs, cooperative cancellation and input bounds OK`);
  } finally {
    await page.close();
  }
}
async function main() {
  const browser = await chromium.launch({executablePath: process.env.SHOAL_CHROMIUM});
  try {
    await runControls(browser, "desktop", {viewport: {width: 1280, height: 900}});
    await runControls(browser, "Pixel 7", devices["Pixel 7"]);
  } finally {
    await browser.close();
  }
}
main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
