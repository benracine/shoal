"use strict";

const assert = require("node:assert/strict");

function deferred() {
  let resolve;
  const promise = new Promise(done => { resolve = done; });
  return {promise, resolve};
}

async function checkRerunRecovery() {
  const {createRerun} = await import("../site/bevy/whale-rerun.mjs");
  for (const stall of ["start", "open", "leave"]) {
    const pending = deferred(), entered = deferred(), sought = deferred();
    const status = {};
    const retry = {addEventListener(_, callback) { this.click = callback; }};
    const mounts = [];
    const doc = {
      baseURI: "https://example.invalid/whale-watch.html",
      createElement: () => ({style: {}, remove() { this.removed = true; }}),
    };
    const host = {ownerDocument: doc, style: {}, append: child => mounts.push(child)};
    const views = [], seeks = [];
    const good = url => ({storeIds: [url], loading: []});
    class WebViewer {
      constructor() { this.id = views.push(this); }
      async start() {
        if (this.id !== 1 || stall === "open") return;
        entered.resolve();
        await pending.promise;
      }
      async open(url) {
        if (this.id === 1 && stall === "open") {
          entered.resolve();
          await pending.promise;
        }
        return good(url);
      }
      async setTime(at) {
        seeks.push([this.id, at]);
        sought.resolve();
      }
      async close() {}
      stop() { this.stopped = true; }
    }
    const rerun = createRerun({host, status, retry, load: async () => ({WebViewer}), timeoutMs: 40});
    const original = rerun.show("ridge_window", 2269);
    await entered.promise;
    if (stall === "leave") {
      rerun.hide();
      await original;
      await rerun.show("clear", 2270);
    } else if (stall === "open") {
      await rerun.show("clear", 2270); // Queued behind an open that never finishes.
    } else {
      await original;
      assert.equal(retry.hidden, false);
      assert.equal(host.hidden, true);
      retry.click(); // Same case and time, via the actual retry binding.
      await sought.promise;
      await rerun.show("clear", 2270);
    }
    const label = "Rerun: Clear direct contact, paused at the replay time. Orbit or scrub inside it.";
    assert.equal(status.textContent, label);
    assert.equal(retry.hidden, true);
    assert.ok(views[0].stopped && mounts[0].removed);
    assert.equal(mounts[1].removed, undefined);
    assert.deepEqual(seeks.at(-1), [2, {
      recording: "https://example.invalid/whale-watch-clear.rrd",
      timeline: "watch_time",
      durationNanos: 2270n * 1_000_000_000n,
      playState: "paused",
    }]);
    pending.resolve(); // The abandoned viewer must not seek or repaint, even when it finishes.
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(status.textContent, label);
    assert.ok(seeks.every(([id]) => id === 2));
  }
  console.log("Native viewer recovers from stalled startup, stalled open, and leaving the tab");
}

module.exports = {checkRerunRecovery};
if (require.main === module) {
  checkRerunRecovery().catch(error => { console.error(error); process.exitCode = 1; });
}
