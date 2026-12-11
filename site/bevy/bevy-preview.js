import { bindRendererClock, openingSecond } from "./viewer-links.js";

// Thin browser controls. Rust decodes the recording, draws the scene, and scores it.
const $ = id => document.getElementById(id);
const canvas = $("bevy-canvas");
const status = $("bevy-status");
const time = $("time"), mode = $("recording"), camera = $("camera"), play = $("play");
const jumps = [...document.querySelectorAll("[data-time]")];
const controls = [time, mode, camera, play, ...jumps];
const END = Number(time.max);
let bevy, second = openingSecond(END), playing = false, yaw = 0.4, pitch = 0.57, last, lastScore;
let drag;
bindRendererClock(() => second);
const clamp = (n, min, max) => Math.max(min, Math.min(n, max));
const pad = n => String(n).padStart(2, "0");

function setPlaying(active) {
  playing = active;
  play.textContent = active ? "Pause" : "Play";
  play.setAttribute("aria-pressed", String(active));
}

function sync() {
  time.value = String(Math.floor(second));
  $("clock").textContent = pad(Math.floor(second / 60)) + ":" + pad(Math.floor(second % 60));
  bevy.set_controls(second, mode.value === "independent", Number(camera.value), yaw, pitch);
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
    const [error, missing, recovery, contact] = snapshot.split("|");
    $("west-error").textContent = error;
    $("west-missing").textContent = missing;
    $("west-recovery").textContent = recovery;
    $("contact").textContent = contact;
  }
  requestAnimationFrame(refresh);
}

function activate() {
  controls.forEach(c => { c.disabled = false; });
  status.hidden = true;
  play.onclick = () => {
    if (second === END) seek(0);
    setPlaying(!playing);
  };
  time.oninput = () => seek(Number(time.value));
  mode.onchange = sync;
  camera.onchange = sync;
  jumps.forEach(button => { button.onclick = () => seek(Number(button.dataset.time)); });
  canvas.addEventListener("pointerdown", event => {
    if (!event.isPrimary || event.button !== 0) return;
    drag = [event.clientX, event.clientY, event.pointerId];
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", event => {
    if (!drag || event.pointerId !== drag[2]) return;
    yaw -= (event.clientX - drag[0]) * 0.008;
    pitch = clamp(pitch + (event.clientY - drag[1]) * 0.005, .13, 1.33);
    camera.value = "2";
    drag = [event.clientX, event.clientY, event.pointerId];
    sync();
  });
  ["pointerup", "pointercancel", "lostpointercapture"].forEach(type => {
    canvas.addEventListener(type, () => { drag = undefined; });
  });
  sync();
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
  bevy.mount(await response.text());
  await ready();
  activate();
} catch (error) {
  console.error(error);
  status.dataset.error = "";
  status.textContent = "Bevy couldn’t start in this browser. The original replay is still available above.";
}
