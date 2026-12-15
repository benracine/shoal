const el = id => document.getElementById("ridge-" + id);
const names = ["Gateway", "A", "B", "C"];
const namesLetters = ["A", "B", "C"];
const slider = el("time"), play = el("play"), mode = el("run");
const clock = el("clock"), status = el("status"), story = el("story");
const buttons = ["order", "gap", "ack"].map(el);
const rows = namesLetters.map(name => {
  const row = document.createElement("tr");
  const label = document.createElement("th");
  label.scope = "row";
  label.textContent = name;
  const interval = document.createElement("td");
  const shore = document.createElement("td");
  row.append(label, interval, shore);
  return {row, interval, shore};
});
const stamp = ms => {
  const total = Math.floor(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};
let wasm, recording, current = 0, active = false, previous, state;
function run() { return mode.value === "flat" ? recording.control : recording.study; }
function setTime(value) {
  current = Math.round(Math.max(0, Math.min(recording.duration_s * 1000, value)));
  slider.value = String(current / 1000);
  clock.value = stamp(current);
  wasm.set_ridge_time(current, mode.value === "flat");
}
function toggle(value) {
  active = value;
  play.textContent = active ? "Pause" : "Play";
}
function seek(value) {
  toggle(false);
  setTime(value);
}
function jumps() {
  const order = run().events.find(e => e.kind === "applied" && e.glider === 3);
  const ack = run().events.find(e => e.kind === "shore_report" && e.report.origin === 3 && e.report.status.applied_id === 1);
  buttons[0].onclick = () => seek(recording.issue_ms);
  buttons[1].disabled = !order;
  buttons[2].disabled = !ack;
  if (order) buttons[1].onclick = () => seek(order.ms);
  if (ack) buttons[2].onclick = () => seek(ack.ms);
}
function paint(data, recordedMs) {
  for (const [i, {interval, shore}] of rows.entries()) {
    interval.textContent = `${data.cadence_s[i]} s`;
    const last = data.shore[i];
    const confirmed = last?.report.status.applied_id === 1;
    shore.dataset.state = confirmed ? "confirmed" : "unconfirmed";
    shore.textContent = confirmed ? "Confirmed" : "Not confirmed";
    if (last) {
      const age = Math.floor((recordedMs - last.report.status.source_ms) / 1000);
      const sample = stamp(last.report.sample.source_ms);
      const detail = document.createElement("small");
      detail.textContent = `via ${names[last.via]} · report ${Math.max(0, age)} s old · sample at ${sample}`;
      shore.append(detail);
    }
  }
  const c = data.shore[2];
  if (recordedMs < recording.issue_ms) story.textContent = "The fleet is surveying at its original cadence.";
  else if (c?.report.status.applied_id === 1) story.textContent = `Shore has C’s confirmation, forwarded by ${names[c.via]}.`;
  else if (data.cadence_s[2] === 30 && data.cadence_s[1] === 60) story.textContent = "C is already sampling faster. B is still on its old cadence, and shore hasn’t heard back from C.";
  else if (data.cadence_s[2] === 30) story.textContent = "C is sampling faster, but shore still hasn’t received its confirmation.";
  else story.textContent = "Shore sent the order. Some gliders still haven’t heard it.";
}
function animate(now) {
  if (active && previous !== undefined) {
    setTime(current + Math.min(100, now - previous) * 15);
    if (current === recording.duration_s * 1000) toggle(false);
  }
  previous = now;
  const next = wasm.ridge_state();
  if (next && next !== state) {
    state = next;
    const [renderedMs, flat, view] = JSON.parse(state);
    if (flat === (mode.value === "flat")) {
      el("bodies").dataset.renderedMs = String(renderedMs);
      paint(view, renderedMs);
      status.hidden = true;
    }
  }
  requestAnimationFrame(animate);
}
async function start() {
  try {
    const [response, module] = await Promise.all([fetch("./ridge-study.json"), import("./bevy-runtime/shoal_bevy_preview.js")]);
    if (!response.ok) throw new Error("recording unavailable");
    const json = await response.text();
    recording = JSON.parse(json);
    wasm = module;
    await wasm.default();
    try { wasm.mount_ridge(json); }
    catch (error) {
      if (!String(error).includes("Using exceptions for control flow")) throw error;
    }
    slider.max = String(recording.duration_s);
    el("bodies").replaceChildren(...rows.map(row => row.row));
    for (const control of [slider, play, mode, ...buttons]) control.disabled = false;
    slider.oninput = () => seek(Number(slider.value) * 1000);
    play.onclick = () => {
      if (!active && current === recording.duration_s * 1000) setTime(0);
      toggle(!active);
    };
    mode.onchange = () => { jumps(); seek(current); };
    jumps();
    const moment = new URLSearchParams(location.search).get("moment");
    const relay = moment === "relay" && run().events.find(event => event.kind === "applied" && event.glider === 3);
    setTime(relay ? relay.ms : 0);
    requestAnimationFrame(animate);
  } catch (error) {
    status.textContent = "This browser couldn’t load the Bevy replay. The recording is available below.";
    const link = document.createElement("a");
    link.href = "./ridge-study.json";
    link.textContent = "Download the Rust recording";
    status.after(link);
    console.error(error);
  }
}
start();
fetch("./ridge-evidence.json", {method: "HEAD"}).then(response => {
  if (response.ok) el("evidence").hidden = false;
}).catch(() => {});
