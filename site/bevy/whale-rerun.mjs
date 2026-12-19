// Select the native viewer without loading it on the default web replay.
const host = document.querySelector("#whale-rerun");
const status = document.querySelector("#whale-rerun-status");
const cases = new Map([
  ["ridge_window", ["Ridge shadow", "./whale-watch.rrd"]],
  ["clear", ["Clear direct contact", "./whale-watch-clear.rrd"]],
  ["partition", ["Complete partition", "./whale-watch-partition.rrd"]],
]);
let instance, activeUrl, recording;
let revision = 0, queue = Promise.resolve();

export function showRerun(linkCase, second) {
  const selected = cases.get(linkCase);
  if (!selected) return queue;
  const [label, file] = selected;
  const url = new URL(file, document.baseURI).href;
  const request = ++revision;
  host.hidden = false;
  host.style.visibility = "hidden";
  status.textContent = `Loading ${label} at the replay time…`;
  queue = queue.then(async () => {
    if (request !== revision) return;
    try {
      instance ??= await start();
      if (request !== revision) return;
      if (activeUrl !== url) {
        const previousUrl = activeUrl;
        const result = await instance.open(url);
        if (result.storeIds.length !== 1 || result.loading.length !== 0) {
          await instance.close(url).catch(() => {});
          throw Error("Recording failed to finish loading");
        }
        activeUrl = url;
        [recording] = result.storeIds;
        if (previousUrl) await instance.close(previousUrl).catch(() => {});
      }
      if (request !== revision) return;
      await instance.setTime({
        recording,
        timeline: "watch_time",
        durationNanos: BigInt(second) * 1_000_000_000n,
        playState: "paused"
      });
      if (request === revision) {
        host.style.visibility = "";
        status.textContent = `Rerun: ${label}, paused at the replay time. Orbit or scrub inside it.`;
      }
    } catch {
      if (request !== revision) return;
      host.hidden = true;
      status.textContent = `Rerun couldn’t open ${label}. Switch to Replay or download the recording.`;
    }
  });
  return queue;
}

async function start() {
  let viewer;
  try {
    const { WebViewer } = await import("./vendor/web-viewer/index.js");
    viewer = new WebViewer();
    await viewer.start(undefined, host, {
      width: "100%",
      height: "100%",
      renderBackend: "webgl",
      theme: "dark",
      hideWelcomeScreen: true,
      analytics: "off",
      allowFullscreen: true,
      checkForUpdatesOnStartup: false
    });
    return viewer;
  } catch (error) {
    viewer?.stop();
    throw error;
  }
}
