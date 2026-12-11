import { lossPatterns, replayScores, scoreTable } from "./replay-scores.js";
import { bindRendererClock, openingSecond } from "./viewer-links.js";

// Rust owns the scene; the shared browser player presents both recordings.
const $ = id => document.getElementById(id);
const canvas = $("bevy-canvas");
const status = $("bevy-status");
const time = $("scrub"), mode = $("recording"), camera = $("camera"), play = $("play"), jump = $("jump");
const controls = [time, mode, camera, play, jump];
const cameraModes = {guided: 0, top: 1, orbit: 2};
const paintTable = scoreTable();
const subscribers = new Set();
let cached, recordings;
const END = Number(time.max);
let bevy, second = openingSecond(END), playing = false, yaw = 0.4, pitch = 0.57, last, lastScore;
let drag;
bindRendererClock(() => second);
const clamp = (n, min, max) => Math.max(min, Math.min(n, max));
const pad = n => String(n).padStart(2, "0");

function notify() {
  const next = { second: Math.floor(second), playing, mobile: mode.value, camera: camera.value };
  if (cached && Object.keys(next).every(key => next[key] === cached[key])) return;
  cached = next;
  subscribers.forEach(listener => listener());
}

function select(recording) {
  mode.value = recording;
  sync();
}

function changeCamera(view) {
  camera.value = view;
  sync();
}

function togglePlaying() {
  if (second === END) seek(0);
  setPlaying(!playing);
}

function setPlaying(active) {
  playing = active;
  play.textContent = active ? "Pause" : "Play";
  play.setAttribute("aria-pressed", String(active));
  notify();
}

function sync() {
  time.value = String(Math.floor(second));
  $("clock-now").textContent = pad(Math.floor(second / 60)) + ":" + pad(Math.floor(second % 60));
  bevy.set_controls(second, mode.value === "independent", cameraModes[camera.value], yaw, pitch);
  for (const pattern of lossPatterns) {
    const run = recordings[pattern], frame = run.frames[Math.min(run.frames.length - 1, Math.floor(second / 10))];
    paintTable(pattern, replayScores(run, frame, second));
  }
  notify();
}

function seek(value) {
  second = clamp(value, 0, END);
  setPlaying(false);
  sync();
}

function refresh(now) {
  if (playing && last !== undefined) {
    second = Math.min(END, second + Math.min(now - last, 100) * .045);
    if (second === END) setPlaying(false);
    sync();
  }
  last = now;
  const snapshot = bevy.score();
  if (snapshot && snapshot !== lastScore) {
    lastScore = snapshot;
    $("contact").textContent = snapshot.split("|")[3];
  }
  requestAnimationFrame(refresh);
}

function activate() {
  controls.forEach(c => { c.disabled = false; });
  status.hidden = true;
  play.onclick = togglePlaying;
  time.oninput = () => seek(Number(time.value));
  mode.onchange = sync;
  camera.onchange = sync;
  jump.onchange = () => {
    if (jump.value !== "") seek(Number(jump.value));
    jump.value = "";
  };
  canvas.addEventListener("pointerdown", event => {
    if (!event.isPrimary || event.button !== 0) return;
    drag = [event.clientX, event.clientY, event.pointerId];
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", event => {
    if (!drag || event.pointerId !== drag[2]) return;
    yaw -= (event.clientX - drag[0]) * 0.008;
    pitch = clamp(pitch + (event.clientY - drag[1]) * 0.005, .13, 1.33);
    camera.value = "orbit";
    drag = [event.clientX, event.clientY, event.pointerId];
    sync();
  });
  ["pointerup", "pointercancel", "lostpointercapture"].forEach(type => {
    canvas.addEventListener(type, () => { drag = undefined; });
  });
  sync();
  window.shoalReplay = {
    snapshot: () => cached,
    subscribe: listener => { subscribers.add(listener); return () => subscribers.delete(listener); },
    seek, play: togglePlaying, camera: changeCamera, select,
  };
  window.dispatchEvent(new Event("shoal-replay-ready"));
  requestAnimationFrame(refresh);
}

function ready() {
  if (canvas.dataset.bevyReady) return Promise.resolve();
  return new Promise((resolve, reject) => {
    const observer = new MutationObserver(() => {
      if (canvas.dataset.bevyReady) {
        clearTimeout(timer);
        observer.disconnect();
        resolve();
      }
    });
    observer.observe(canvas, {attributeFilter: ["data-bevy-ready"]});
    const timer = setTimeout(() => {
      observer.disconnect();
      reject(new Error("Bevy did not start in time"));
    }, 25000);
  });
}

try {
  if (!document.createElement("canvas").getContext("webgl2")) throw new Error("WebGL2 unavailable");
  const [module, response] = await Promise.all([
    import("./bevy-runtime/shoal_bevy_preview.js"),
    fetch("./reconnect-replay.json"),
  ]);
  if (!response.ok) throw new Error("Recording unavailable");
  bevy = module;
  await bevy.default();
  const json = await response.text();
  recordings = JSON.parse(json);
  bevy.mount(json);
  await ready();
  activate();
} catch (error) {
  console.error(error);
  status.dataset.error = "";
  status.textContent = "Bevy couldn’t start in this browser. ";
  const fallback = document.createElement("a");
  fallback.href = "./reconnect-viewer.html?t=" + Math.floor(second);
  fallback.textContent = "Open the JavaScript replay at this time";
  status.append(fallback);
}
