// Select the native viewer without loading it on the default web replay.
const cases = new Map([
  ["ridge_window", ["Ridge shadow", "./whale-watch.rrd"]],
  ["clear", ["Clear direct contact", "./whale-watch-clear.rrd"]],
  ["partition", ["Complete partition", "./whale-watch-partition.rrd"]],
]);

export function createRerun({
  host, status, retry,
  load = () => import("./vendor/web-viewer/index.js"),
  timeoutMs = 20_000,
}) {
  let session, active, latest, revision = 0, queue = Promise.resolve();

  function dispose(state) {
    if (!state) return;
    state.mount.remove();
    try { state.viewer?.stop(); } catch { /* Cleanup must not block the next attempt. */ }
  }

  async function update(state, signal, url, second, isCurrent) {
    if (!state.viewer) {
      const { WebViewer } = await load();
      signal.throwIfAborted();
      state.viewer = new WebViewer();
      try {
        await state.viewer.start(undefined, state.mount, {
          width: "100%", height: "100%", renderBackend: "webgl", theme: "dark",
          hideWelcomeScreen: true, analytics: "off", allowFullscreen: true,
          checkForUpdatesOnStartup: false
        });
      } finally {
        if (signal.aborted) dispose(state);
      }
      signal.throwIfAborted();
    }
    if (!isCurrent()) return;
    if (state.url !== url) {
      const previousUrl = state.url;
      const result = await state.viewer.open(url);
      signal.throwIfAborted();
      if (result.storeIds.length !== 1 || result.loading.length !== 0) {
        throw Error("Recording failed to finish loading");
      }
      state.url = url;
      [state.recording] = result.storeIds;
      if (previousUrl) await state.viewer.close(previousUrl).catch(() => {});
      signal.throwIfAborted();
    }
    if (!isCurrent()) return;
    await state.viewer.setTime({
      recording: state.recording,
      timeline: "watch_time",
      durationNanos: BigInt(second) * 1_000_000_000n,
      playState: "paused"
    });
  }

  function show(linkCase, second) {
    if (!cases.has(linkCase)) return queue;
    latest = [linkCase, second];
    const [label, file] = cases.get(linkCase);
    const url = new URL(file, host.ownerDocument.baseURI).href;
    const request = ++revision;
    const isCurrent = () => request === revision;
    host.hidden = false;
    host.style.visibility = "hidden";
    retry.hidden = true;
    status.textContent = `Loading ${label} at the replay time…`;
    queue = queue.then(async () => {
      if (!isCurrent()) return;
      if (!session) {
        const mount = host.ownerDocument.createElement("div");
        mount.style.height = "100%";
        host.append(mount);
        session = {mount};
      }
      const state = session;
      const controller = new AbortController();
      active = controller;
      const {signal} = controller;
      const cancelled = new Promise((_, reject) => {
        signal.addEventListener("abort", () => reject(signal.reason), {once: true});
      });
      const timer = setTimeout(() => controller.abort(), timeoutMs);
      try {
        await Promise.race([cancelled, update(state, signal, url, second, isCurrent)]);
        if (isCurrent()) {
          host.style.visibility = "";
          status.textContent = `Rerun: ${label}, paused at the replay time. Orbit or scrub inside it.`;
        }
      } catch {
        dispose(state);
        session = undefined;
        if (isCurrent()) {
          host.hidden = true;
          retry.hidden = false;
          status.textContent = `Rerun couldn’t open ${label}. Switch to Replay or download the recording.`;
        }
      } finally {
        clearTimeout(timer);
        active = undefined;
      }
    });
    return queue;
  }

  retry.addEventListener("click", () => { if (latest) void show(...latest); });
  const hide = () => {
    revision++;
    active?.abort();
  };
  return {show, hide};
}
