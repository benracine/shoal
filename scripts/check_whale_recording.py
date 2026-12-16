#!/usr/bin/env python3
"""Independently audit the whale-watch recorder's facts from its event stream."""

import argparse
import hashlib
import json
from pathlib import Path


def require(check, note):
    """Fail even when Python is launched with optimization enabled."""
    if not check:
        raise ValueError(note)


def audit_arm(arm, record):
    """Rebuild evidence timing and airtime without trusting the exported scores."""
    events = arm["events"]
    require(all(a["second"] <= b["second"] for a, b in zip(events, events[1:])),
            "out-of-order events")
    captures = {e["call"]: e["second"] for e in events if e["kind"] == "heard"}
    require(sorted(captures.values()) == record["calls_s"], "captured calls drifted")
    cache, parts, applications = {}, set(), set()
    ready = None
    sends = duplicates = retries = 0
    slots = []
    for e in events:
        time, kind = e["second"], e["kind"]
        if kind == "applied":
            require(e["vehicle"] not in applications, "duplicate applied command")
            applications.add(e["vehicle"])
        elif kind == "confirmed":
            require(e["vehicle"] in applications, "confirmation preceded application")
        elif kind == "sent":
            sends += 1
            retries += int(e["retry"])
            require(len(set(e["available"])) == len(e["available"]), "repeated contact")
            require(e["from"] not in e["available"], "self-contact")
            require(all(node in range(4) for node in e["available"]), "unknown contact")
            require(set(e["to"]).issubset(e["available"]), "delivery on absent link")
            require(not e["retry"] or e["payload"] != "routine", "untracked routine retry")
            slots.append((time, e["from"], e["available"]))
            if arm["policy"] == "star" and e["from"] != 0:
                require(all(to == 0 for to in e["to"]), "star used a peer")
        elif kind == "fragment":
            key = (e["observer"], e["call"])
            identity = (*key, e["half"])
            require(identity not in parts, "duplicate advanced the recording")
            require(e["half"] in (0, 1), "unknown half")
            require(e["observed_s"] == captures[e["call"]] <= time,
                    "invalid observation provenance")
            parts.add(identity)
            cache[key] = e["observed_s"]
            times = sorted(t for (observer, call), t in cache.items()
                           if observer == key[0] and (observer, call, 0) in parts
                           and (observer, call, 1) in parts)
            if ready is None and any(times[i + 2] - t <= 900
                                     for i, t in enumerate(times[:-2])):
                ready = time
        elif kind == "duplicate":
            duplicates += 1
    require(arm["ready_s"] == ready, "reported readiness differs from the ledger")
    require(arm["before_deadline"] == (ready is not None and ready < record["deadline_s"]),
            "incorrect deadline verdict")
    require(arm["frames"] == sends and arm["airtime_ms"] == sends * 3200,
            "incorrect airtime")
    require(arm["duplicate_fragments"] == duplicates, "incorrect duplicate count")
    require(arm["since_last_call_s"] ==
            (None if ready is None else ready - record["calls_s"][-1]), "incorrect latency")
    require(arm["retry_frames"] == retries, "incorrect retry count")
    require(sends == 390 and all(time == 10 * (i + 1) and sender == i % 4
                                 for i, (time, sender, _) in enumerate(slots)),
            "changed transmission schedule")
    return ready, slots, retries


def audit(path):
    """Verify all paired cases and print a small, machine-readable review summary."""
    raw = path.read_bytes()
    record = json.loads(raw)
    require(record["schema_version"] == 2 and record["frame_bytes"] == 32, "unknown schema")
    arms = {(arm["case"], arm["policy"]): audit_arm(arm, record) for arm in record["runs"]}
    cases = ("ridge_window", "clear", "partition")
    require(len(record["runs"]) == len(arms) == 6, "need exactly six unique runs")
    for case in cases:
        require(arms[(case, "star")][1] == arms[(case, "relay")][1],
                f"unequal contact opportunity or fixed slots for {case}")
    return {
        "sha256": hashlib.sha256(raw).hexdigest(),
        "deadline_s": record["deadline_s"],
        "review_ready_s": {case: {p: arms[(case, p)][0] for p in ("star", "relay")}
                           for case in cases},
        "retry_frames": {case: {p: arms[(case, p)][2] for p in ("star", "relay")}
                         for case in cases},
    }


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("recording", type=Path)
    print(json.dumps(audit(cli.parse_args().recording), indent=2))
