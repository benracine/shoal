// Renderer links still navigate normally without JavaScript.
export function openingSecond(max = 3600) {
  const value = new URL(location.href).searchParams.get("t");
  return value !== null && /^\d{1,4}$/.test(value) ? Math.min(Number(value), max) : 0;
}

export function bindRendererClock(readSecond, fallback = openingSecond, {readState} = {}) {
  for (const link of document.querySelectorAll(".renderer-tabs a:not([aria-current])")) {
    link.addEventListener("click", async (event) => {
      if (event.defaultPrevented || event.button !== 0 ||
          event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      const url = new URL(link.href);
      let timer;
      let seconds = fallback();
      try {
        const current = await Promise.race([
          Promise.resolve().then(readSecond),
          new Promise(resolve => { timer = setTimeout(resolve, 850); }),
        ]);
        if (Number.isFinite(current)) seconds = current;
      } catch {
        // A renderer that's unavailable must not make its neighbor unreachable.
      } finally {
        clearTimeout(timer);
      }
      if (Number.isFinite(seconds)) url.searchParams.set("t", String(Math.max(0, Math.floor(seconds))));
      // Preserve the richer state for the custom 3D players; Rerun accepts only time.
      const state = readState?.();
      const isCustomPlayer = /\/(reconnect-viewer|bevy-replay)\.html$/.test(url.pathname);
      location.assign(state && isCustomPlayer ? replayUrl(url, state).href : url.href);
    });
  }
}

export const playbackRates = [1, 10, 60];
export const cameras = ["guided", "top", "orbit"];
export const recordingNames = ["partition", "independent"];
const defaultOrbit = [.4, .57];

export function openingReplay(max = 3600) {
  const params = new URL(location.href).searchParams;
  const rate = Number(params.get("rate"));
  const camera = params.get("camera");
  const recording = params.get("recording");
  const orbit = (params.get("orbit") || "").split(",").map(Number);
  const validOrbit = orbit.length === 2 && orbit.every(Number.isFinite) && orbit[1] >= .13 && orbit[1] <= 1.33;
  return {
    second: openingSecond(max),
    rate: playbackRates.includes(rate) ? rate : 10,
    camera: cameras.includes(camera) ? camera : matchMedia("(prefers-reduced-motion: reduce)").matches ? "top" : "guided",
    mobile: recordingNames.includes(recording) ? recording : "partition",
    yaw: validOrbit ? orbit[0] % (Math.PI * 2) : defaultOrbit[0],
    pitch: validOrbit ? orbit[1] : defaultOrbit[1],
  };
}

export function replayUrl(destination, state) {
  const url = new URL(destination, location.href);
  url.searchParams.set("t", String(Math.floor(state.second)));
  url.searchParams.set("recording", state.mobile);
  url.searchParams.set("camera", state.camera);
  url.searchParams.set("rate", String(state.rate));
  if (state.camera === "orbit") {
    url.searchParams.set("orbit", [(state.yaw % (Math.PI * 2)).toFixed(4), state.pitch.toFixed(4)].join(","));
  } else url.searchParams.delete("orbit");
  return url;
}

export function sampleSecond(second) {
  return 10 * Math.floor(second / 10);
}

export function stepSample(second, direction) {
  return Math.max(0, Math.min(3600, direction < 0 ? 10 * (Math.ceil(second / 10) - 1) : sampleSecond(second) + 10));
}
