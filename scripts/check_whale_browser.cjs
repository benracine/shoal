"use strict";
const assert = require("node:assert/strict");
const {checkRerunRecovery} = require("./check_whale_rerun.cjs");
const {chromium} = require(process.env.SHOAL_PLAYWRIGHT || "playwright");
const base = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";
const url = route => new URL(route, base).href;

async function check(browser, width, height) {
  const page = await browser.newPage({
    viewport: {width, height}, deviceScaleFactor: 1, isMobile: width < 500, hasTouch: width < 500,
  });
  const wasm = [];
  page.on("request", request => {
    if (request.url().endsWith(".wasm")) wasm.push(request.url());
  });
  try {
    await page.goto(base, {waitUntil: "domcontentloaded"});
    assert.ok(!await page.getByRole("navigation", {name: "Replay renderers"}).isVisible(),
      "legacy renderers are not in the flagship's first view");
    assert.ok(await page.getByRole("heading", {name: "Before the ship arrives"}).isVisible());
    assert.match(await page.locator(".watch-result").textContent(), /Relay 37:50.*Direct 58:00.*Deadline 42:00/);
    assert.ok(await page.getByLabel("Underwater links").isVisible());
    assert.ok(await page.locator(".comparison").evaluate(element =>
      Boolean(element.compareDocumentPosition(document.querySelector(".chapters"))
        & Node.DOCUMENT_POSITION_FOLLOWING)));
    const play = page.getByRole("button", {name: "Play comparison"});
    await page.waitForFunction(() => !document.querySelector("#play").disabled);
    const playBounds = await play.boundingBox();
    assert.ok(playBounds && playBounds.y + playBounds.height <= height, "Play below the fold");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    assert.deepEqual(wasm, [], "replay must not fetch either engine before opt-in");
    const tabs = page.getByRole("tablist", {name: "Replay view"});
    await tabs.waitFor();
    assert.deepEqual(await tabs.getByRole("tab").allTextContents(), ["Replay", "Bevy", "Rerun"]);
    assert.ok((await tabs.boundingBox()).y + (await tabs.boundingBox()).height <= height);
    assert.equal(await tabs.getByRole("tab", {name: "Replay"}).getAttribute("aria-selected"), "true");
    await page.getByRole("button", { name: "Shore sends order" }).press("Enter");
    assert.match(await page.locator("#whale-status").textContent(), /send possible whale calls ahead/);
    const relay = page.locator('[data-arm="relay"]');
    const seek = second => page.getByRole("slider", {name: "Mission time"}).evaluate((input, value) => {
      input.value = String(value);
      input.dispatchEvent(new Event("input", {bubbles: true}));
    }, second);
    await page.getByRole("button", {name: "C applies it", exact: true}).click();
    assert.equal(await page.locator("#clock").textContent(), "20:30");
    assert.equal(await relay.locator(".applied").textContent(), "Applied");
    assert.equal(await relay.locator(".ack").textContent(), "No confirmation");
    const comparisonTop = () => page.locator(".comparison").evaluate(element =>
      element.getBoundingClientRect().top + window.scrollY);
    const topAtApplication = await comparisonTop();
    await page.getByRole("button", {name: "Shore finds out", exact: true}).click();
    assert.equal(await page.locator("#clock").textContent(), "36:20");
    assert.equal(await relay.locator(".ack").textContent(), "Confirmed");
    assert.equal(await relay.locator(".verdict").textContent(), "Waiting for evidence");
    assert.equal(await comparisonTop(), topAtApplication, "Document layout must not jump");
    await seek(2179);
    assert.equal(await relay.locator(".ack").textContent(), "No confirmation");
    await seek(2269); // A future fragment must not be counted even one second early.
    assert.equal(await relay.locator(".calls").textContent(), "2 / 3");
    assert.equal(await relay.locator(".partial").textContent(), "1 incomplete call");
    assert.ok(await relay.locator(".partial").isVisible());
    assert.equal(await relay.locator(".verdict").textContent(), "Waiting for evidence");
    await play.click();
    await page.waitForFunction(() => document.querySelector("#clock").value === "37:50"
      && document.querySelector("#play").textContent === "Play comparison");
    assert.equal(await relay.locator(".calls").textContent(), "3 / 3");
    assert.ok(!await relay.locator(".partial").isVisible());
    assert.equal(await relay.locator(".verdict").textContent(), "Ready at 37:50");
    await seek(2269); // Scrubbing backwards must hide evidence that was not yet available.
    assert.equal(await relay.locator(".verdict").textContent(), "Waiting for evidence");
    await page.getByRole("button", { name: "Ship arrives" }).press("Enter");
    assert.match(await page.locator("#whale-status").textContent(), /Only the relay run/);
    assert.deepEqual(await page.locator(".verdict").allTextContents(),
      ["Missed the deadline", "Ready at 37:50"]);
    await page.evaluate(() => window.scrollTo(0, 0));
    for (const verdict of await page.locator(".verdict").all()) {
      const bounds = await verdict.boundingBox();
      assert.ok(bounds.y >= 0 && bounds.y + bounds.height <= height, `Verdict below fold at ${width}`);
    }
    assert.equal(await page.getByText("Compare the other link conditions", {exact: true}).count(), 0);
    await page.getByLabel("Underwater links").selectOption("clear");
    assert.deepEqual(await page.locator(".verdict").allTextContents(),
      ["Ready at 37:20", "Ready at 37:20"]);
    await page.getByLabel("Underwater links").selectOption("partition");
    assert.ok(await page.getByRole("button", {name: "C applies it", exact: true}).isDisabled());
    assert.ok(await page.getByRole("button", {name: "Shore finds out", exact: true}).isDisabled());
    assert.deepEqual(await page.locator(".verdict").allTextContents(),
      ["Missed the deadline", "Missed the deadline"]);
    await page.getByRole("button", { name: "Surface upload" }).press("Enter");
    assert.deepEqual(await page.locator(".verdict").allTextContents(),
      ["Arrived late at 58:00", "Arrived late at 58:00"]);
    assert.equal(await page.getByRole("link", {name: "How we checked it", exact: true}).getAttribute("href"),
      "./docs/whale-watch-verification.html");
    const doc = await page.request.get(url("docs/whale-watch.html"));
    assert.ok(doc.ok());
    const chapter = await doc.text();
    assert.ok(chapter.includes("What arrives at shore"));
    assert.ok(chapter.includes('href="../whale-watch.html">Watch the paired replay'));
    assert.ok(await page.getByRole("link", {name: "Read the study", exact: true}).isVisible());
    assert.ok((await page.request.get(url("ridge.html"))).ok(), "previous ridge example still reachable");
    const hub = await page.request.get(url("docs/"));
    assert.ok(hub.ok());
    const hubMarkup = await hub.text();
    assert.ok(hubMarkup.includes('href="../whale-watch.html">Watch the two runs'));
    assert.ok(hubMarkup.includes('href="whale-watch.html#what-arrives-at-shore">Read the results'));
    if (width === 1440) {
      const loaded = [];
      page.on("response", response => {
        if (/\.rrd$/.test(response.url()) && response.ok()) loaded.push(response.url());
      });
      const picker = page.getByLabel("Underwater links");
      await tabs.getByRole("tab", {name: "Rerun"}).click();
      for (const [value, title, asset] of [
        ["partition", "Complete partition", /whale-watch-partition(?:-[0-9a-f]+)?\.rrd$/],
        ["clear", "Clear direct contact", /whale-watch-clear(?:-[0-9a-f]+)?\.rrd$/],
        ["ridge_window", "Ridge shadow", /whale-watch(?:-[0-9a-f]+)?\.rrd$/],
      ]) {
        await picker.selectOption(value);
        await page.getByRole("button", {name: "Ship arrives"}).click();
        await page.getByText(`Rerun: ${title}, paused at the replay time. Orbit or scrub inside it.`, {exact: true})
          .waitFor({timeout: 25000});
        assert.equal(await page.locator("#clock").textContent(), "42:00");
        assert.ok(loaded.some(location => asset.test(location)), `Missing loaded Rerun asset for ${title}`);
        assert.ok(await page.locator("#whale-rerun canvas").first().isVisible());
      }
    }
    if (width === 390) {
      await page.route("**/bevy-runtime/shoal_bevy_preview.js", route => route.abort());
      await page.route("**/vendor/web-viewer/index.js", route => route.abort());
      // A native renderer failure must preserve the current case and replay time.
      await tabs.getByRole("tab", {name: "Rerun"}).click();
      await page.getByText(/Rerun couldn’t open Complete partition/).waitFor();
      assert.ok(await page.getByRole("button", {name: "Retry Rerun"}).isVisible());
      await page.getByRole("button", {name: "Retry Rerun"}).click();
      await page.getByText(/Rerun couldn’t open Complete partition/).waitFor();
      assert.equal(await page.locator("#clock").textContent(), "58:00");
      assert.equal(await page.locator("#link-case").inputValue(), "partition");
      // A left-arrow and a left swipe both advance to the adjacent view in their direction.
      await tabs.getByRole("tab", {name: "Rerun"}).press("ArrowLeft");
      await page.getByText("3D is unavailable here. Switch to Replay to keep watching.", {exact: true}).waitFor();
      assert.equal(await tabs.getByRole("tab", {name: "Bevy"}).getAttribute("aria-selected"), "true");
      await tabs.getByRole("tab", {name: "Bevy"}).press("Home");
      assert.equal(await tabs.getByRole("tab", {name: "Replay"}).getAttribute("aria-selected"), "true");
      const client = await page.context().newCDPSession(page);
      await tabs.scrollIntoViewIfNeeded();
      const rowBounds = await tabs.boundingBox();
      const y = Math.round(rowBounds.y + rowBounds.height / 2);
      const x = Math.round(rowBounds.x + rowBounds.width * .75);
      const touch = (type, touchPoints) => client.send("Input.dispatchTouchEvent", {type, touchPoints});
      await touch("touchStart", [{x, y}]);
      for (const shift of [24, 53, 85]) await touch("touchMove", [{x:x-shift, y}]);
      await touch("touchEnd", []);
      assert.equal(await tabs.getByRole("tab", {name: "Bevy"}).getAttribute("aria-selected"), "true");
      await page.getByLabel("Underwater links").selectOption("ridge_window");
      await tabs.getByRole("tab", {name: "Rerun"}).click();
      await page.getByText("Rerun couldn’t open Ridge shadow. Switch to Replay or download the recording.", {exact: true}).waitFor();
      await tabs.getByRole("tab", {name: "Replay"}).click();
      await page.getByRole("button", {name: "Ship arrives"}).click();
      assert.deepEqual(await page.locator(".verdict").allTextContents(),
        ["Missed the deadline", "Ready at 37:50"], "basic replay survives either embed failing");
    }
    await page.goto(url("whale-watch.html"), {waitUntil: "domcontentloaded"});
    await page.waitForFunction(() => !document.querySelector("#play").disabled);
    assert.equal(await page.getByRole("button", {name: "Play comparison"}).count(), 1);
    assert.equal(await page.getByRole("tablist", {name: "Replay view"}).getByRole("tab").count(), 3);
    assert.equal(await page.locator("a.chapter-next").getAttribute("href"), "./docs/whale-watch.html");
    if (width === 1440) {
      await page.keyboard.press("ArrowRight");
      await page.waitForURL(url("docs/whale-watch.html"));
      await page.goBack();
      assert.equal(page.url(), url("whale-watch.html"));
      await page.keyboard.press("ArrowLeft");
      await page.waitForURL(url("rustdoc/"));
      await page.goto(url("docs/whale-watch.html#what-arrives-at-shore"));
      assert.ok(await page.locator("#what-arrives-at-shore").isVisible(), "copied results link remains valid");
      await page.getByRole("link", {name:"Watch the paired replay", exact:true}).click();
      await page.waitForURL(url("whale-watch.html"));
    }
    if (width === 390) {
      const client = await page.context().newCDPSession(page);
      for (const entry of ["", "whale-watch.html"]) {
        await page.goto(url(entry), {waitUntil: "domcontentloaded"});
        const y = await page.locator("#whale-status").evaluate(el =>
          Math.round(el.getBoundingClientRect().top + el.getBoundingClientRect().height / 2));
        const touch = (type, touchPoints) => client.send("Input.dispatchTouchEvent", {type, touchPoints});
        await touch("touchStart", [{x:290,y}]);
        for (const x of [265,225,180,145]) await touch("touchMove", [{x,y}]);
        await touch("touchEnd", []);
        await page.waitForURL(url("docs/whale-watch.html"));
        await page.goBack();
        assert.equal(page.url(), url(entry), "Back restores the exact replay entry URL");
      }
    }
  } finally {
    await page.close();
  }
}

(async () => {
  await checkRerunRecovery();
  const browser = await chromium.launch({executablePath: process.env.SHOAL_CHROMIUM,
    args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]});
  try {
    for (const [width, height] of [[320, 640], [390, 844], [1440, 900]]) {
      await check(browser, width, height);
    }
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
