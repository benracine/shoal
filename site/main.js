const replay = document.getElementById("interactive-replay");
const host = document.getElementById("viewer");
const status = document.getElementById("status");

function setStatus(message, state = "ok") {
  if (!status) {
    return;
  }
  status.textContent = message;
  status.dataset.state = state;
}

async function main() {
  if (!host) {
    throw new Error("missing #viewer");
  }

  const version = host.dataset.rerunVersion;
  const rrd = new URL(host.dataset.rrd || "./shoal.rrd", document.baseURI).href;

  if (version !== "0.45.0") {
    throw new Error(`viewer pin mismatch: ${version}`);
  }

  setStatus(`Starting Rerun ${version}…`);
  const { WebViewer } = await import("./vendor/web-viewer/index.js");
  const viewer = new WebViewer();
  // analytics "off" skips Rerun's one-time usage-data notice and sends nothing.
  // allowFullscreen helps phones use the canvas without our chrome in the way.
  await viewer.start(rrd, host, {
    width: "100%",
    height: "100%",
    hideWelcomeScreen: true,
    analytics: "off",
    allowFullscreen: true,
    checkForUpdatesOnStartup: false,
    theme: "dark",
    // Prefer WebGL on constrained mobile GPUs; desktop still gets a solid path.
    renderBackend: prefersWebGl() ? "webgl" : "webgpu",
    memoryLimit: "1GiB",
  });
  setStatus("Replay ready. Use the timeline to move through the run.");
}

/** True when the device looks phone-sized or WebGPU is missing. */
function prefersWebGl() {
  const narrow =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(max-width: 720px), (pointer: coarse)").matches;
  const noGpu =
    typeof navigator !== "undefined" &&
    !("gpu" in navigator);
  return narrow || noGpu;
}

let started = false;

function startWhenOpen() {
  if (!replay?.open || started) {
    return;
  }
  started = true;
  main().catch((err) => {
    console.error(err);
    host?.setAttribute("hidden", "");
    setStatus("This browser could not start the replay. Use the captured clip or download the recording above.", "error");
  });
}

replay?.addEventListener("toggle", startWhenOpen);
startWhenOpen();
