import {makeNetwork} from "./whale-network.mjs";
import {createRerun} from "./whale-rerun.mjs";
import {atTime, loadWatch} from "./whale-timeline.mjs";

const time = document.getElementById("time"), play = document.getElementById("play");
const clock = document.getElementById("clock"), status = document.getElementById("whale-status");
const panel = Object.fromEntries([...document.querySelectorAll("[data-arm]")].map(node => [
  node.dataset.arm, {
    ...Object.fromEntries(["calls", "partial", "applied", "ack", "verdict"].map(key => [key, node.querySelector("." + key)])),
    network: makeNetwork(node.querySelector(".network"))
  }
]));
const stamp = seconds => `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
const chapters = Object.fromEntries(["order", "applied", "confirmed", "ready", "deadline", "surface"].map(id => [id, document.getElementById(id)]));
const casePicker = document.getElementById("link-case");
const caseNotes = {
  ridge_window: "A ridge blocks the direct path from the listening glider. Nearby gliders have brief contact.",
  clear: "The listening glider can send straight to shore. A relay saves no time.",
  partition: "No other node can hear the listening glider underwater. Both runs have to wait for the surface upload."
};
let frame = 0, renderedSecond = -1, bevy, linkCase = "ridge_window", beats;
const reducedMotion = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;

const nodeNames = ["Shore", "Glider A", "Glider B", "Glider C"];
const focusHeading = document.querySelector(".scene-focus");

function sendPulse(arm, link, second) {
  if (!bevy) return;
  if (arm === "relay" && focusHeading) {
    const receiver = link?.payload === "call_fragment" ? Math.min(...link.to) : Infinity;
    const caption = Number.isFinite(receiver)
      ? `Peer relay · ${nodeNames[link.from]} → ${nodeNames[receiver]}`
      : "Peer relay · Glider C and ridge";
    if (focusHeading.textContent !== caption) focusHeading.textContent = caption;
  }
  if (!link) {
    bevy.set_whale_pulse(arm === "star" ? 0 : 1, 0, 0, 0, 0);
    return;
  }
  const listened = link.to.reduce((mask, id) => mask | (1 << id), 0);
  const category = link.payload === "call_fragment" ? 2 : link.payload === "order" ? 1 : 0;
  bevy.set_whale_pulse(arm === "star" ? 0 : 1, link.from, listened, category,
    reducedMotion ? 0.5 : Math.min(1, (second - link.second) / 10));
}

function enhance(scene) {
  let loading;
  return () => loading ??= (async () => {
    const message = document.getElementById("status-3d");
    const canvas = document.getElementById("scene-3d");
    message.textContent = "Loading the 3D network…";
    try {
      const runtime = await import("./bevy-runtime/shoal_bevy_preview.js");
      await runtime.default();
      canvas.hidden = false;
      try {
        runtime.mount_whale_watch();
      } catch (error) {
        if (!String(error).includes("Using exceptions for control flow")) throw error;
      }
      const deadline = performance.now() + 8000;
      while (!runtime.whale_frame_started()) {
        if (performance.now() >= deadline) throw Error("The Bevy scene did not start.");
        await new Promise(resolve => setTimeout(resolve, 50));
      }
      bevy = runtime;
      if (typeof runtime.set_whale_focus === "function") {
        const focus = document.getElementById("focus-3d");
        if (focus) {
          function selectFocus(enabled) {
            runtime.set_whale_focus(enabled, Boolean(reducedMotion));
            focus.setAttribute("aria-pressed", String(enabled));
            canvas.classList.toggle("focused", enabled);
          }
          selectFocus(false);
          focus.addEventListener("click", () => selectFocus(focus.getAttribute("aria-pressed") !== "true"));
          focus.hidden = false;
        } else {
          runtime.set_whale_focus(false, Boolean(reducedMotion));
        }
      }
      renderedSecond = -1;
      paint(scene, Number(time.value));
      message.textContent = "3D network loaded. It follows the same replay clock.";
    } catch {
      canvas.hidden = true;
      message.textContent = "3D is unavailable here. Switch to Replay to keep watching.";
    }
  })();
}

function bindViews(loadBevy) {
  const rerun = createRerun({
    host: document.querySelector("#whale-rerun"),
    status: document.querySelector("#whale-rerun-status"),
    retry: document.querySelector("#whale-rerun-retry"),
  });
  const row = document.querySelector(".viewer-switch");
  const root = row.closest(".whale-watch");
  const tabs = [...row.querySelectorAll("[role=tab]")];
  let current = 0, touch;
  const show = (index, moveFocus = false) => {
    current = Math.max(0, Math.min(tabs.length - 1, index));
    for (const [i, tab] of tabs.entries()) {
      const active = i === current;
      tab.setAttribute("aria-selected", String(active));
      tab.tabIndex = active ? 0 : -1;
      document.getElementById(tab.getAttribute("aria-controls")).hidden = !active;
    }
    root.dataset.view = tabs[current].id.slice(5);
    if (moveFocus) tabs[current].focus();
    if (current === 1) void loadBevy();
    if (current === 2) { stop(); void rerun.show(linkCase, Number(time.value)); }
    else rerun.hide();
  };
  tabs.forEach((tab, i) => tab.addEventListener("click", () => show(i)));
  row.addEventListener("keydown", event => {
    const next = {ArrowLeft: current - 1, ArrowRight: current + 1, Home: 0, End: tabs.length - 1}[event.key];
    if (next === undefined || event.altKey || event.ctrlKey || event.shiftKey || event.metaKey) return;
    event.preventDefault();
    event.stopPropagation();
    show(next, true);
  });
  row.addEventListener("touchstart", event => {
    touch = event.touches.length === 1 ? event.touches[0] : undefined;
  }, {passive: true});
  row.addEventListener("touchcancel", () => { touch = undefined; });
  row.addEventListener("touchend", event => {
    if (!touch) return;
    const {clientX, clientY} = event.changedTouches[0];
    const x = clientX - touch.clientX, y = clientY - touch.clientY;
    touch = undefined;
    if (Math.abs(x) < 42 || Math.abs(x) < 1.5 * Math.abs(y)) return;
    event.preventDefault();
    show(current + (x < 0 ? 1 : -1));
  }, {passive: false});
  return () => { if (current === 2) void rerun.show(linkCase, Number(time.value)); };
}

function paint(scene, second, poseTime = second) {
  bevy?.set_whale_time?.(poseTime);
  if (second === renderedSecond) return;
  renderedSecond = second;
  time.value = String(second);
  time.setAttribute("aria-valuetext", stamp(second));
  clock.value = stamp(second);
  const runs = scene.pairs.get(linkCase);
  const star = atTime(runs.get("star"), second), relay = atTime(runs.get("relay"), second);
  const nextStatus = storyAt(scene, second, star, relay);
  if (status.textContent !== nextStatus) status.textContent = nextStatus;
  for (const [key, state] of [["star", star], ["relay", relay]]) {
    const ui = panel[key];
    ui.network(state.link);
    sendPulse(key, state.link, second);
    ui.calls.textContent = `${state.complete} / 3`;
    ui.partial.hidden = state.partial === 0;
    ui.partial.textContent = state.partial === 1 ? "1 incomplete call" : `${state.partial} incomplete calls`;
    ui.applied.textContent = state.applied ? "Applied" : state.issued ? "Not yet" : "Not sent";
    ui.ack.textContent = state.accepted ? "Confirmed" : state.issued ? "No confirmation" : "Not sent";
    ui.verdict.textContent = state.ready === null
      ? second >= scene.deadline ? "Missed the deadline" : "Waiting for evidence"
      : state.ready < scene.deadline ? `Ready at ${stamp(state.ready)}` : `Arrived late at ${stamp(state.ready)}`;
    ui.verdict.dataset.state = state.ready !== null && state.ready < scene.deadline ? "ready" : "waiting";
  }
}
function storyAt(scene, second, star, relay) {
  const starReady = star.ready !== null && star.ready < scene.deadline;
  const relayReady = relay.ready !== null && relay.ready < scene.deadline;
  if (second >= scene.surface && (starReady || relayReady)) {
    if (relayReady && !starReady) return "Relay beat the deadline. Direct only needed the surface upload.";
    if (starReady && relayReady) return "Both runs beat the deadline. Relaying didn't save time on this trace.";
  }
  if (second >= scene.surface) return "Both runs needed the surface upload. Neither beat the deadline.";
  if (second >= scene.deadline) {
    if (starReady && relayReady) return "The ship arrives. Both runs got enough evidence to shore in time.";
    if (!starReady && !relayReady) return "The ship arrives. Neither run got enough evidence to shore in time.";
    return "The ship arrives. Only the relay run got enough evidence to shore in time.";
  }
  if (relay.ready !== null && star.ready === null) return "The last fragment reaches shore. Relay is ready for review; direct only is still waiting.";
  if (relay.ready !== null && star.ready !== null) return "Both runs have enough evidence for review.";
  if ((relay.accepted || star.accepted) && second === beats.confirmed) return "Shore learns C applied the order. That's confirmation, not complete call evidence.";
  if ((relay.applied || star.applied) && second === beats.applied) return "C applies the order. Shore doesn’t know it yet.";
  if (relay.partial && !star.partial) return "Shore has part of a call in the relay run. It can’t count it until the rest arrives.";
  if (second >= scene.calls[0]) return "C hears a possible call. Shore needs three complete calls to begin review.";
  if (relay.applied && !star.applied) return "C applied the order relayed by a neighbor. Direct only is still waiting.";
  if (second >= scene.order) return "Shore asks the gliders to send possible whale calls ahead of routine data.";
  return `Ship enters the watch area at ${stamp(scene.deadline)}.`;
}

function moments(scene) {
  const pair = scene.pairs.get(linkCase);
  const first = predicate => {
    const found = [...pair.values()].flatMap(run => {
      const beat = run.find(predicate);
      return beat ? [beat.second] : [];
    });
    return found.length ? Math.min(...found) : null;
  };
  return { order: scene.order, applied: first(s => s.applied), confirmed: first(s => s.accepted),
    ready: first(s => s.ready !== null), deadline: scene.deadline, surface: scene.surface };
}

function updateChapters(beats) {
  for (const [id, button] of Object.entries(chapters)) {
    button.disabled = beats[id] === null;
    if (button.disabled) button.removeAttribute("title");
    else button.title = stamp(beats[id]);
  }
}

function stop() {
  cancelAnimationFrame(frame);
  frame = 0;
  play.textContent = "Play comparison";
}
try {
  const response = await fetch("./whale-recording.json");
  if (!response.ok) throw Error("Request failed");
  const scene = loadWatch(await response.json());
  time.max = String(scene.endS);
  time.value = "0";
  time.disabled = play.disabled = false;
  beats = moments(scene);
  updateChapters(beats);
  paint(scene, 0);
  const refreshViewer = bindViews(enhance(scene));
  casePicker.disabled = false;
  casePicker.addEventListener("change", () => {
    if (!scene.pairs.has(casePicker.value)) return;
    stop();
    linkCase = casePicker.value;
    beats = moments(scene);
    updateChapters(beats);
    document.getElementById("link-description").textContent = caseNotes[linkCase];
    renderedSecond = -1;
    paint(scene, Number(time.value));
    refreshViewer();
  });
  const seek = second => { stop(); paint(scene, second); refreshViewer(); };
  time.addEventListener("input", () => seek(Number(time.value)));
  for (const [id, button] of Object.entries(chapters)) {
    button.addEventListener("click", () => {
      if (beats[id] !== null) seek(beats[id]);
    });
  }
  play.addEventListener("click", () => {
    if (frame) { stop(); return; }
    const current = Number(time.value);
    // From the opening, start when shore sends the order.
    const origin = current === 0 || current >= scene.endS ? scene.order : current;
    paint(scene, origin);
    refreshViewer();
    const next = [beats.ready, beats.deadline]
      .filter(second => second !== null && second > origin)
      .sort((a, b) => a - b)[0] ?? scene.endS;
    const start = performance.now();
    play.textContent = "Pause";
    function tick(now) {
      const poseTime = Math.min(next, origin + (now - start) * .1);
      const second = Math.floor(poseTime);
      paint(scene, second, reducedMotion ? second : poseTime);
      if (second < next) frame = requestAnimationFrame(tick);
      else { stop(); refreshViewer(); }
    }
    frame = requestAnimationFrame(tick);
  });
} catch {
  status.textContent = "The recording could not load. Reload to try again.";
}
