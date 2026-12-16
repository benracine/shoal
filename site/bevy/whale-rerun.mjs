// Heavy renderer and recording are both opt-in.
const open = document.querySelector("#open-whale-rerun");
const host = document.querySelector("#whale-rerun");
const status = document.querySelector("#whale-rerun-status");

open.addEventListener("click", async () => {
  open.disabled = true;
  status.textContent = "Loading the ridge replay in Rerun…";
  let viewer;
  try {
    const { WebViewer } = await import("./vendor/web-viewer/index.js");
    viewer = new WebViewer();
    host.hidden = false;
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
    const second = Number(document.querySelector("#time").value);
    await viewer.setTime({
      timeline: "watch_time",
      durationNanos: BigInt(second) * 1_000_000_000n,
      playState: "paused"
    });
    status.textContent = "Rerun opened at the replay time. Use its own timeline to inspect the data.";
  } catch {
    viewer?.stop();
    host.hidden = true;
    status.textContent = "Rerun couldn’t open here. You can still download the recording.";
    open.disabled = false;
  }
});
