import { WebViewer } from "./vendor/web-viewer/index.js";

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
  const viewer = new WebViewer();
  await viewer.start(rrd, host, {
    width: "100%",
    height: "100%",
    hideWelcomeScreen: true,
  });
  setStatus(`Rerun ${version} · ${rrd}`);
}

main().catch((err) => {
  console.error(err);
  setStatus(err instanceof Error ? err.message : String(err), "error");
});
