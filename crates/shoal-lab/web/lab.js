"use strict";

const form = document.querySelector("#lab");
const runButton = document.querySelector("#run");
const cancelButton = document.querySelector("#cancel");
const runLink = document.querySelector("#run-link");
const runLinkNote = document.querySelector("#run-link-note");
const settingsFallback = document.querySelector("#settings-fallback");
const settingsLink = document.querySelector("#settings-link");
const starterNote = document.querySelector("#interview-note");
const resetStarter = document.querySelector("#reset-starter");
const statusLine = document.querySelector("#status");
const output = document.querySelector("#results");
const preset = document.querySelector("#preset");
const seeds = document.querySelector("#seeds");
const loss = document.querySelector("#loss");
const count = document.querySelector("#case-count");
const strategies = Array.from(form.querySelectorAll("[name=strategy]"));
const labels = {round_robin: "Round-robin", freshest_first: "Freshest first", value_per_byte: "Value per byte"};
const hours = {quick: 1, reference: 12};
const interview = {
  preset: "quick",
  seeds: [1, 2],
  loss_percent: [0, 30],
  strategies: ["freshest_first", "value_per_byte"],
};
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const units = new Intl.NumberFormat("en", {maximumFractionDigits: 0});
const human = (value, unit) => `${units.format(value)} ${unit}`;
const validId = (id) => typeof id === "string" && /^[a-f0-9]{1,32}-[0-9]{1,20}$/.test(id);
let active = 0;
let batch;
let cancellable = null;
let cancelAsked = false;

function message(text, error = false) {
  if (statusLine.textContent !== text) statusLine.textContent = text;
  statusLine.classList.toggle("error", error);
}

function list(raw, name, maxItems, maxValue) {
  const parts = raw.split(",").map((part) => part.trim());
  if (!parts.length || parts.length > maxItems || parts.some((part) => !/^\d+$/.test(part))) {
    throw new Error(`${name}: enter 1 to ${maxItems} comma-separated whole numbers.`);
  }
  const values = parts.map(Number);
  if (values.some((value) => !Number.isSafeInteger(value) || value > maxValue)) {
    throw new Error(`${name}: use values from 0 to ${maxValue}.`);
  }
  if (new Set(values).size !== values.length) throw new Error(`${name}: remove duplicate values.`);
  return values;
}

function validate(presetName, seedText, lossText, packs) {
  if (!Object.hasOwn(hours, presetName)) throw new Error("Choose a known run length.");
  if (!packs.length || new Set(packs).size !== packs.length ||
      packs.some((pack) => !Object.hasOwn(labels, pack))) {
    throw new Error("Choose at least one distinct packing strategy.");
  }
  const query = {
    preset: presetName,
    seeds: list(seedText, "Seeds", 12, 4294967295),
    loss_percent: list(lossText, "Packet loss", 6, 100),
    strategies: packs,
  };
  const total = query.seeds.length * query.loss_percent.length * packs.length;
  if (total > 48 || total * hours[presetName] > 144) {
    throw new Error("Reduce the batch to at most 48 runs and 144 simulated hours.");
  }
  return {query, total};
}

function request() {
  return validate(preset.value, seeds.value, loss.value,
    strategies.filter((option) => option.checked).map((option) => option.value));
}

function settings(params) {
  const keys = ["settings", "length", "seeds", "loss", "packing"];
  if (keys.some((key) => params.getAll(key).length !== 1) || params.get("settings") !== "1") {
    throw new Error("This settings URL is incomplete or uses an unknown version.");
  }
  const seedText = params.get("seeds");
  const lossText = params.get("loss");
  const packing = params.get("packing");
  if (seedText.length > 155 || lossText.length > 30 || packing.length > 80) {
    throw new Error("This settings URL contains too many inputs.");
  }
  return validate(params.get("length"), seedText, lossText, packing.split(",")).query;
}

function existingRun(id) {
  runLinkNote.hidden = !id;
  if (!id) return;
  const url = new URL(location.href);
  url.search = new URLSearchParams({run: id});
  url.hash = "";
  runLink.href = url.href;
}

document.querySelector("#copy-settings").addEventListener("click", async () => {
  settingsFallback.hidden = true;
  try {
    const {query} = request();
    const url = new URL(location.href);
    url.search = new URLSearchParams({
      settings: "1", length: query.preset, seeds: query.seeds.join(","),
      loss: query.loss_percent.join(","), packing: query.strategies.join(","),
    });
    url.hash = "";
    try {
      await navigator.clipboard.writeText(url.href);
      message("Settings URL copied.");
    } catch {
      settingsLink.value = url.href;
      settingsFallback.hidden = false;
      settingsLink.focus();
      settingsLink.select();
      message("Select and copy the settings URL.");
    }
  } catch (error) {
    message(error.message, true);
  }
});

cancelButton.addEventListener("click", async () => {
  const id = cancellable;
  const token = active;
  if (!id || cancelAsked) return;
  cancelAsked = true;
  cancelButton.disabled = true;
  try {
    const res = await fetch(`/api/runs/${encodeURIComponent(id)}`, {method: "DELETE"});
    if (!res.ok) await responseJson(res);
  } catch (error) {
    if (token !== active || cancellable !== id) return;
    cancelAsked = false;
    cancelButton.disabled = false;
    message(error.message, true);
  }
});

function allowCancel(id) {
  cancellable = id;
  cancelButton.hidden = !id;
  cancelButton.disabled = cancelAsked;
}

function previewCount() {
  try {
    const {total} = request();
    count.textContent = `${total} ${total === 1 ? "run" : "runs"}`;
  } catch {
    count.textContent = "Check inputs";
  }
}

function restore(query) {
  preset.value = query.preset;
  seeds.value = query.seeds.join(", ");
  loss.value = query.loss_percent.join(", ");
  strategies.forEach((option) => { option.checked = query.strategies.includes(option.value); });
  previewCount();
}

async function responseJson(res) {
  if (res.ok) return res.json();
  const data = await res.json().catch(() => ({}));
  const error = new Error(data.error || `The service returned HTTP ${res.status}.`);
  error.status = res.status;
  throw error;
}

function post(path, data) {
  return fetch(path, {
    method: "POST",
    headers: {"Content-Type": "application/json"},
    body: JSON.stringify(data),
  });
}

async function follow(id, token, restoreForm = false) {
  while (token === active) {
    const job = await fetch(`/api/runs/${encodeURIComponent(id)}`, {cache: "no-store"}).then(responseJson);
    if (token !== active) return;
    if (restoreForm) {
      restore(job.request);
      restoreForm = false;
    }
    const pending = job.status === "queued" || job.status === "running";
    allowCancel(pending ? id : null);
    if (job.status === "cancelled") {
      message("Batch cancelled. No partial results were saved.");
      return;
    }
    if (job.status === "complete") {
      show(job.batch);
      return;
    }
    if (job.status === "failed") throw new Error("The batch failed. Try again with a smaller batch.");
    message(job.status === "cancelling" || cancelAsked ? "Stopping after the current case…" :
      job.status === "running" ? "Running simulations…" : "Queued. Waiting for a worker…");
    await sleep(500);
  }
}

resetStarter.addEventListener("click", () => restore(interview));
form.addEventListener("input", previewCount);
form.addEventListener("submit", async (event) => {
  event.preventDefault();
  let data;
  try {
    data = request();
  } catch (error) {
    message(error.message, true);
    return;
  }
  const token = ++active;
  runButton.disabled = true;
  cancelAsked = false;
  try {
    message("Submitting batch…");
    const accepted = await post("/api/runs", data.query).then(responseJson);
    if (token !== active) return;
    if (!validId(accepted.id)) throw new Error("The service returned an invalid run ID.");
    const url = new URL(location.href);
    url.searchParams.set("run", accepted.id);
    history.pushState(null, "", url);
    output.hidden = true;
    existingRun(accepted.id);
    await follow(accepted.id, token);
  } catch (error) {
    if (token === active) message(error.message, true);
  } finally {
    if (token === active) {
      runButton.disabled = false;
      allowCancel(null);
    }
  }
});

async function revisit() {
  const token = ++active;
  const params = new URL(location.href).searchParams;
  const id = params.get("run");
  const fromWalkthrough = params.get("preset") === "interview";
  starterNote.hidden = !fromWalkthrough;
  resetStarter.hidden = !fromWalkthrough;
  output.hidden = true;
  cancelAsked = false;
  allowCancel(null);
  existingRun(validId(id) ? id : null);
  runButton.disabled = validId(id);
  if (!validId(id)) {
    try {
      if (params.has("settings")) restore(settings(params));
      else if (fromWalkthrough) restore(interview);
      message("Ready to run.");
    } catch (error) {
      message(error.message, true);
    }
    return;
  }
  message("Looking up the batch…");
  try {
    await follow(id, token, true);
  } catch (error) {
    if (token === active) {
      if (error.status === 404) {
        existingRun(null);
        try {
          if (params.has("settings")) restore(settings(params));
          else if (fromWalkthrough) restore(interview);
        } catch {
          // A stale run must not apply invalid settings.
        }
      }
      message(error.message, true);
    }
  } finally {
    if (token === active) {
      runButton.disabled = false;
      allowCancel(null);
    }
  }
}
window.addEventListener("popstate", revisit);
void revisit();

function cell(row, text, header = false) {
  const td = document.createElement(header ? "th" : "td");
  td.textContent = text;
  if (header) td.scope = "row";
  row.append(td);
  return td;
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0 ? (sorted[middle - 1] + sorted[middle]) / 2 : sorted[middle];
}

function showGroups(rows) {
  const groups = new Map();
  for (const row of rows) {
    const key = `${row.loss_percent}:${row.strategy}`;
    if (!groups.has(key)) groups.set(key, {loss: row.loss_percent, strategy: row.strategy, errors: []});
    groups.get(key).errors.push(row.median_error_m);
  }
  const metrics = Array.from(groups.values())
    .map((entry) => ({...entry, error: median(entry.errors)}))
    .sort((a, b) => a.loss - b.loss || a.error - b.error);
  const max = Math.max(1, ...metrics.map((entry) => entry.error));
  const target = document.querySelector("#groups");
  target.replaceChildren();
  for (const metric of metrics) {
    const tr = target.insertRow();
    cell(tr, `${metric.loss}%`, true);
    cell(tr, labels[metric.strategy]);
    cell(tr, metric.errors.length);
    const td = cell(tr, "");
    const content = document.createElement("span");
    content.className = "metric";
    const bar = document.createElement("progress");
    bar.max = max;
    bar.value = metric.error;
    bar.setAttribute("aria-hidden", "true");
    content.append(human(metric.error, "m"), bar);
    td.append(content);
  }
}

function show(data) {
  batch = data;
  document.querySelector("#config").textContent =
    `${data.duration_s / 3600} h per run · ${data.vehicles} gliders · ${data.trackers} trackers · ${data.acoustic_range_m / 1000} km link range`;
  showGroups(data.rows);
  const body = document.querySelector("#runs");
  body.replaceChildren();
  for (const row of data.rows) {
    const tr = body.insertRow();
    cell(tr, row.seed, true);
    cell(tr, `${row.loss_percent}%`);
    cell(tr, labels[row.strategy]);
    cell(tr, human(row.median_error_m, "m"));
    cell(tr, human(row.p95_error_m, "m"));
    cell(tr, human(row.median_status_age_s, "s"));
    cell(tr, `${units.format(row.tracking_fraction * 100)}%`);
    cell(tr, units.format(row.bytes_sent));
    cell(tr, row.digest);
    const replay = document.createElement("button");
    replay.type = "button";
    replay.className = "secondary";
    replay.textContent = "Get RRD";
    replay.setAttribute("aria-label", `Get RRD for seed ${row.seed}, ${row.loss_percent}% loss, ${labels[row.strategy]}`);
    replay.addEventListener("click", () => downloadRecording(data.preset, row, replay));
    cell(tr, "").append(replay);
  }
  output.hidden = false;
  message(`Completed ${data.rows.length} ${data.rows.length === 1 ? "run" : "runs"}.`);
}

function download(blob, filename) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

document.querySelector("#csv").addEventListener("click", () => {
  if (!batch) return;
  const config = ["preset", "duration_s", "vehicles", "trackers", "domain_m", "speed_m_s", "acoustic_range_m", "corruption_probability"];
  const fields = ["seed", "loss_percent", "strategy", "digest", "median_error_m", "p95_error_m", "median_status_age_s", "tracking_fraction", "bytes_sent"];
  const outcomes = ["delivered", "lost", "corrupt", "out_of_range"];
  const rows = batch.rows.map((row) => [
    ...config.map((field) => batch[field]),
    ...fields.map((field) => row[field]),
    ...outcomes.map((name) => row.receptions.find((entry) => entry.outcome === name).count),
  ].join(","));
  const csv = [[...config, ...fields, ...outcomes].join(","), ...rows].join("\n") + "\n";
  download(new Blob([csv], {type: "text/csv;charset=utf-8"}), "shoal-scenarios.csv");
});

async function downloadRecording(selectedPreset, row, button) {
  button.disabled = true;
  const recordingStatus = document.createElement("span");
  recordingStatus.setAttribute("role", "status");
  recordingStatus.textContent = " Preparing…";
  button.after(recordingStatus);
  try {
    const response = await post("/api/recording", {
      preset: selectedPreset, seed: row.seed, strategy: row.strategy, loss_percent: row.loss_percent,
    });
    if (!response.ok) await responseJson(response);
    download(await response.blob(), `shoal-${selectedPreset}-${row.seed}-${row.loss_percent}-${row.strategy}.rrd`);
    recordingStatus.remove();
  } catch (error) {
    recordingStatus.textContent = ` ${error.message}`;
    setTimeout(() => recordingStatus.remove(), 7000);
  } finally {
    button.disabled = false;
  }
}
