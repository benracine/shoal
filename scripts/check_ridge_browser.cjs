// Browser parity for the real packaged Bevy/WASM player and Rust recording.
const assert = require("node:assert/strict");
const path = require("node:path");
const { chromium } = require(process.env.SHOAL_PLAYWRIGHT || "playwright");

async function check() {
  const browser = await chromium.launch({ executablePath: process.env.SHOAL_CHROMIUM, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  try {
    for (const width of [390, 1200]) {
      const page = await browser.newPage({ viewport: { width, height: 860 } });
      const stem = process.env.SHOAL_PUBLIC_PREVIEW || "http://127.0.0.1:8765/";
      const recording = await (await page.request.get(new URL("ridge-study.json", stem).href)).json();
      await page.goto(new URL("ridge.html", stem).href);
      await page.waitForFunction(() => document.querySelector("#ridge-bodies")?.dataset.renderedMs === "0");
      await page.getByRole("button", { name: "Applied, not confirmed" }).click();
      const applied = recording.study.events.find(e => e.kind === "applied" && e.glider === 3);
      await page.waitForFunction(ms => document.querySelector("#ridge-bodies")?.dataset.renderedMs === String(ms), applied.ms);
      const rows = page.locator("#ridge-bodies tr");
      assert.match(await rows.nth(1).innerText(), /60 s[\s\S]*Not confirmed/i, "B remains on its old cadence");
      assert.match(await rows.nth(2).innerText(), /30 s[\s\S]*Not confirmed/i, "C has applied without shore confirmation");
      await page.getByRole("button", { name: "Confirmation arrives" }).click();
      const confirmed = recording.study.events.find(e => e.kind === "shore_report" && e.report.origin === 3 && e.report.status.applied_id === 1);
      await page.waitForFunction(ms => document.querySelector("#ridge-bodies")?.dataset.renderedMs === String(ms), confirmed.ms);
      const reportAge = Math.floor((confirmed.ms - confirmed.report.status.source_ms) / 1_000);
      assert.match(await rows.nth(2).innerText(), new RegExp(`Confirmed[\\s\\S]*via A.*report ${reportAge} s old`, "i"));
      const canvas = page.locator("#ridge-canvas");
      const pixelCheck = await page.evaluate(async data => {
        const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const small = document.createElement("canvas");
        small.width = 96;
        small.height = 64;
        const ctx = small.getContext("2d");
        ctx.drawImage(image, 0, 0, 96, 64);
        const pixels = ctx.getImageData(0, 0, 96, 64).data;
        let brightMagenta = 0;
        let terrain = 0;
        for (let i = 0; i < pixels.length; i += 4) {
          const [r, g, b] = [pixels[i], pixels[i+1], pixels[i+2]];
          if (r > 210 && g < 30 && b > 210) brightMagenta++;
          if (r < 105 && g > 35 && g < 170 && b > 45 && g - r > 10) terrain++;
        }
        return {brightMagenta, terrain};
      }, (await canvas.screenshot()).toString("base64"));
      assert.ok(pixelCheck.brightMagenta < 10, "Bevy materials must not render as fallback magenta");
      assert.ok(pixelCheck.terrain > 40, "seabed must be drawn, not a blank canvas");
      const stage = await canvas.boundingBox();
      assert.ok(stage && stage.height > 140 && stage.width <= width, "canvas fits the viewport");
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
      const destination = process.env.SHOAL_RIDGE_SCREENSHOT_DIR;
      if (destination) {
        await page.getByRole("button", {name: "Applied, not confirmed"}).click();
        await page.waitForFunction(ms => document.querySelector("#ridge-bodies")?.dataset.renderedMs === String(ms), applied.ms);
        await page.screenshot({path: path.join(destination, `ridge-${width}.png`), fullPage: true});
      }
      await page.goto(new URL("ridge.html?moment=relay", stem).href);
      await page.waitForFunction(ms => document.querySelector("#ridge-bodies")?.dataset.renderedMs === String(ms), applied.ms);
      await page.close();
    }
  } finally {
    await browser.close();
  }
}
check().catch(error => { console.error(error); process.exitCode = 1; });
