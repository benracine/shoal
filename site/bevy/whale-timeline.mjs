/** Derive both display panels from the recorded event ledger on one clock. */
export function loadWatch(recording) {
  const { schema_version: version, runs, calls_s: calls, deadline_s: deadline, surface_s: surface } = recording;
  const cases = ["ridge_window", "clear", "partition"];
  if (version !== 2 || recording.frame_bytes !== 32 || runs?.length !== 6 ||
      calls?.length !== 3 || ![...calls, deadline, surface].every(Number.isSafeInteger)) {
    throw Error("Unexpected whale-watch recording");
  }
  const pairs = new Map(cases.map(mode => [mode, new Map()]));
  let endS = 0;
  for (const run of runs) {
    const pair = pairs.get(run.case);
    if (!pair || !["star", "relay"].includes(run.policy) || pair.has(run.policy)) {
      throw Error("Recording has an unknown or repeated treatment");
    }
    const snapshots = indexRun(run.events);
    pair.set(run.policy, snapshots);
    endS = Math.max(endS, snapshots.at(-1).second);
  }
  if (endS < Math.max(deadline, surface, ...calls)) throw Error("Recording ends too early");
  const order = pairs.get("ridge_window").get("star").find(snapshot => snapshot.issued)?.second;
  if (!Number.isSafeInteger(order) || order >= calls[0]) throw Error("Recording has no opening order");
  return { pairs, endS, deadline, surface, calls, order };
}

function indexRun(events) {
  const result = [{ second: 0, issued: false, heard: 0, complete: 0,
    partial: 0, accepted: false, applied: false, ready: null, link: null }];
  const calls = new Map();
  let visual = result[0];
  for (const event of events) {
    const { second, kind } = event;
    if (!Number.isSafeInteger(second) || second < visual.second) throw Error("Unordered recording");
    switch (kind) {
      case "issued": visual = { ...visual, issued: true }; break;
      case "heard": visual = { ...visual, heard: visual.heard + 1 }; break;
      case "applied":
        if (event.vehicle === 3) visual = { ...visual, applied: true };
        break;
      case "confirmed":
        if (event.vehicle === 3) visual = { ...visual, accepted: true };
        break;
      case "sent":
        if (![0, 1, 2, 3].includes(event.from) || !Array.isArray(event.to) || !Array.isArray(event.available) ||
            new Set(event.available).size !== event.available.length ||
            !event.available.every(id => [0, 1, 2, 3].includes(id) && id !== event.from) ||
            !event.to.every(id => event.available.includes(id)) ||
            new Set(event.to).size !== event.to.length ||
            !event.to.every(id => [0, 1, 2, 3].includes(id) && id !== event.from) ||
            !["routine", "ack", "order", "call_fragment"].includes(event.payload)) {
          throw Error("Invalid recorded transmission");
        }
        visual = { ...visual, link: { second, from: event.from, to: event.to, available: event.available, payload: event.payload } };
        break;
      case "fragment": {
        const key = `${event.observer}:${event.call}`;
        if (![0, 1].includes(event.half) || event.observed_s > second) throw Error("Invalid fragment");
        const prior = calls.get(key) ?? 0;
        const next = prior | (1 << event.half);
        calls.set(key, next);
        if (next !== prior) {
          visual = { ...visual, complete: visual.complete + (next === 3 ? 1 : 0),
            partial: visual.partial + (prior === 0 ? 1 : next === 3 ? -1 : 0) };
        }
        break;
      }
      case "review_ready":
        if (visual.complete < 3 || visual.ready !== null) throw Error("Invalid evidence milestone");
        visual = { ...visual, ready: second };
        break;
      case "duplicate":
      case "surface_upload": break;
      default: throw Error("Unknown whale-watch event");
    }
    visual = { ...visual, second };
    result.push(visual);
  }
  return result;
}

/** Last event at or before the shared time, including all simultaneous events. */
export function atTime(snapshots, second) {
  let low = 0;
  let high = snapshots.length;
  while (low < high) {
    const middle = Math.floor((low + high) / 2);
    if (snapshots[middle].second <= second) low = middle + 1;
    else high = middle;
  }
  return snapshots[Math.max(0, low - 1)];
}
