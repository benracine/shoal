import {makeNetwork} from "./whale-network.mjs";
import {atTime, loadWatch} from "./whale-timeline.mjs";

const time = document.getElementById("time"), play = document.getElementById("play");
const clock = document.getElementById("clock"), status = document.getElementById("status");
const panel = Object.fromEntries([...document.querySelectorAll("[data-arm]")].map(node => [
  node.dataset.arm, {
    ...Object.fromEntries(["calls", "partial", "ack", "verdict"].map(key => [key, node.querySelector("." + key)])),
    network: makeNetwork(node.querySelector(".network"))
  }
]));
const stamp = seconds => `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
const chapters = Object.fromEntries(["order", "deadline", "surface"].map(id => [id, document.getElementById(id)]));
const casePicker = document.getElementById("link-case");
const caseNotes = {
  ridge_window: "A ridge blocks the direct path from the listening glider. Nearby gliders have brief contact.",
  clear: "The listening glider can send straight to shore. A relay saves no time.",
  partition: "No other node can hear the listening glider underwater. Both runs have to wait for the surface upload."
};
let frame = 0, renderedSecond = -1, bevy, linkCase = "ridge_window";
const reducedMotion = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;

function sendPulse(arm, link, second) {
  if (!bevy) return;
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
  const button = document.getElementById("load-3d");
  button.addEventListener("click", async () => {
    const message = document.getElementById("status-3d");
    const canvas = document.getElementById("scene-3d");
    button.disabled = true;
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
      renderedSecond = -1;
      paint(scene, Number(time.value));
      message.textContent = "3D network loaded. It follows the same replay clock.";
    } catch {
      canvas.hidden = true;
      message.textContent = "3D is unavailable here. The replay above still works.";
    }
  });
}

function paint(scene, second) {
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
    ui.ack.textContent = state.accepted ? "Received" : state.issued ? "Not yet received" : "Not sent";
    ui.verdict.textContent = state.ready === null
      ? second >= scene.deadline ? "Missed the deadline" : "Waiting for evidence"
      : state.ready < scene.deadline ? `Ready at ${stamp(state.ready)}` : `Arrived late at ${stamp(state.ready)}`;
    ui.verdict.dataset.state = state.ready !== null && state.ready < scene.deadline ? "ready" : "waiting";
  }
}
function storyAt(scene, second, star, relay) {
  if (second >= scene.surface) {
    return "Glider C surfaces and uploads its calls. This is the fallback when an underwater path is unavailable.";
  }
  if (second >= scene.deadline) {
    const starReady = star.ready !== null && star.ready < scene.deadline;
    const relayReady = relay.ready !== null && relay.ready < scene.deadline;
    const outcome = starReady === relayReady
      ? starReady ? "Both runs got enough calls to shore in time." : "Neither run got enough calls to shore."
      : relayReady ? "Only the relay run got enough calls to shore in time."
        : "Only the direct run got enough calls to shore in time.";
    return `The ship enters the watch area. ${outcome}`;
  }
  if (relay.ready !== null && star.ready === null) return "The third complete call reaches shore through the relays. Direct only is still waiting.";
  if (relay.partial && !star.partial && relay.ready === null) {
    return "Shore has part of a call in the relay run. It can’t count it until the rest arrives.";
  }
  if (second >= scene.calls[0]) return "Glider C has heard a possible call. Shore needs three complete calls before it can review the evidence.";
  if (relay.applied && !star.applied) return "A neighbor passes the order to Glider C. In the direct-only run, C hasn’t heard it.";
  if (second >= scene.order) return "Shore asks the gliders to send possible whale calls ahead of routine data.";
  return `Ship enters the watch area at ${stamp(scene.deadline)}.`;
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
  paint(scene, 0);
  enhance(scene);
  casePicker.disabled = false;
  casePicker.addEventListener("change", () => {
    if (!scene.pairs.has(casePicker.value)) return;
    stop();
    linkCase = casePicker.value;
    document.getElementById("link-description").textContent = caseNotes[linkCase];
    renderedSecond = -1;
    paint(scene, Number(time.value));
  });
  const seek = second => { stop(); paint(scene, second); };
  time.addEventListener("input", () => seek(Number(time.value)));
  for (const [id, second] of Object.entries({
    "order": scene.order, deadline: scene.deadline, surface: scene.surface
  })) {
    const button = chapters[id];
    button.disabled = false;
    button.addEventListener("click", () => seek(second));
  }
  play.addEventListener("click", () => {
    if (frame) { stop(); return; }
    const current = Number(time.value);
    // From the opening, start when shore sends the order.
    const origin = current === 0 || current >= scene.endS ? scene.order : current;
    paint(scene, origin);
    const start = performance.now();
    play.textContent = "Pause";
    function tick(now) {
      const second = Math.min(scene.endS, Math.floor(origin + (now - start) * .1));
      paint(scene, second);
      if (second < scene.endS) frame = requestAnimationFrame(tick);
      else stop();
    }
    frame = requestAnimationFrame(tick);
  });
} catch {
  status.textContent = "The recording could not load. Reload to try again.";
}
