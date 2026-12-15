import { bindRendererClock, openingSecond } from "./viewer-links.js";

const replay = document.getElementById("interactive-replay");
const host = document.getElementById("viewer");
const status = document.getElementById("status");
const jumps = document.getElementById("replay-jumps");
const query = new URL(location.href).searchParams;
const reference = query.get("replay") === "reference";
const archive = document.getElementById("earlier-experiments");
if (archive && location.hash === "#earlier-experiments") archive.open = true;
let lastBookmark = openingSecond();
let openViewer;

bindRendererClock(async () => {
  const state = await openViewer?.getState();
  const current = state?.recordings[0]?.currentTime;
  return current?.timeline === "elapsed" ? Number(current.time) / 1e9 : lastBookmark;
}, () => lastBookmark);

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
  const rrd = new URL(reference ? host.dataset.reference : host.dataset.rrd, document.baseURI).href;
  if (reference) {
    const rendererTabs = document.querySelector(".renderer-tabs");
    if (rendererTabs) rendererTabs.hidden = true;
    document.getElementById("replay-title").textContent = "12-glider reference replay";
    document.getElementById("replay-intro").textContent = "This is the twelve-hour reference run from Acoustic Frame Packing. Its clock starts at launch and does not line up with the partition comparison.";
    document.getElementById("paired-return").hidden = false;
    document.getElementById("front-evidence").hidden = true;
    document.getElementById("replay-description").textContent = "Reference recording";
    host.setAttribute("aria-label", "Rerun recording of the 12-glider reference scenario");
    document.getElementById("paired-key").hidden = true;
    document.getElementById("paired-fallback").hidden = true;
  }

  if (version !== "0.45.0") {
    throw new Error(`viewer pin mismatch: ${version}`);
  }

  setStatus(`Starting Rerun ${version}…`);
  const { WebViewer } = await import("./vendor/web-viewer/index.js");
  const viewer = await startViewer(WebViewer);
  await viewer.open(rrd);
  if (reference) {
    setStatus("Reference replay ready. Use this recording’s own timeline to move through the run.");
    return;
  }

  const seek = async (seconds) => {
    await viewer.setTime({
      timeline: "elapsed",
      durationNanos: BigInt(seconds) * 1_000_000_000n,
      playState: "paused",
    });
    lastBookmark = Number(seconds);
  };
  await seek(lastBookmark);
  openViewer = viewer;
  setStatus("Paired replay ready. Both maps share the same clock.");
  document.getElementById("paired-fallback").hidden = true;
  for (const button of jumps.querySelectorAll("button")) {
    button.addEventListener("click", async () => {
      try {
        await seek(button.dataset.seconds);
        setStatus(button.textContent);
      } catch (error) {
        console.error(error);
        setStatus("Could not jump. Use the elapsed timeline to move through the run.", "error");
      }
    });
  }
  jumps.hidden = false;
}

/** A reported WebGPU interface doesn't guarantee a usable graphics adapter. */
async function startViewer(WebViewer) {
  const options = {
    width: "100%",
    height: "100%",
    hideWelcomeScreen: true,
    analytics: "off",
    allowFullscreen: true,
    checkForUpdatesOnStartup: false,
    theme: "dark",
    memoryLimit: "1GiB",
  };
  const backend = prefersWebGl() ? "webgl" : "webgpu";
  const viewer = new WebViewer();
  try {
    await viewer.start(undefined, host, {...options, renderBackend: backend});
    return viewer;
  } catch (error) {
    if (backend === "webgl") throw error;
    viewer.stop();
    host.replaceChildren();
    setStatus("WebGPU is unavailable. Trying WebGL…");
    const fallback = new WebViewer();
    await fallback.start(undefined, host, {...options, renderBackend: "webgl"});
    return fallback;
  }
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
    setStatus("This browser could not start the replay. Use the 3D replay or download the recording above.", "error");
  });
}

replay?.addEventListener("toggle", startWhenOpen);
if (replay && (reference || query.has("t") || location.hash === "#interactive-replay")) {
  if (archive) archive.open = true;
  replay.open = true;
  replay.scrollIntoView();
  startWhenOpen();
}
