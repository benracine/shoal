// Select the native viewer without loading it on the default web replay.
const host = document.querySelector("#whale-rerun");
const status = document.querySelector("#whale-rerun-status");
let instance, pending, revision = 0;

export async function showRerun(linkCase, second) {
  const request = ++revision;
  if (linkCase !== "ridge_window") {
    host.hidden = true;
    status.textContent = "Rerun has a recording for Ridge shadow only. Use Replay or Bevy for this case.";
    return;
  }
  status.textContent = instance ? "Seeking to the replay time…" : "Loading the ridge replay in Rerun…";
  try {
    host.hidden = false;
    instance ??= await (pending ??= start());
    if (request !== revision) return;
    await instance.setTime({
      timeline: "watch_time",
      durationNanos: BigInt(second) * 1_000_000_000n,
      playState: "paused"
    });
    if (request === revision) status.textContent = "Rerun opens at the replay time. Orbit or scrub inside it to inspect the recording.";
  } catch {
    if (request !== revision) return;
    host.hidden = true;
    status.textContent = "Rerun couldn’t open here. Switch to Replay or download the recording.";
  }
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
    await viewer.open(new URL("./whale-watch.rrd", document.baseURI).href);
    return viewer;
  } catch (error) {
    viewer?.stop();
    pending = undefined;
    throw error;
  }
}
