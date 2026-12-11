import React, { useEffect, useState, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import { createPortal } from "react-dom";
import { Button } from "@base-ui/react/button";
import { Menu } from "@base-ui/react/menu";
import { Slider } from "@base-ui/react/slider";
import { Toggle } from "@base-ui/react/toggle";
import { ToggleGroup } from "@base-ui/react/toggle-group";
import { gliderName } from "./replay-scores.js";
import { playbackRates, replayUrl, sampleSecond, stepSample } from "./viewer-links.js";
import "./reconnect-controls.css";

const duration = 3600;
const stops = [[0, "Start"], [300, "Blackout starts"], [1200, "Plume moves"], [2400, "Reconnect"], [3600, "End"]];
const modes = [["guided", "Guided"], ["top", "Top"], ["orbit", "Orbit"]];
const patterns = [["partition", "Fleet blackout"], ["independent", "Scattered loss"]];
const time = (s) => [Math.floor(s / 60), s % 60].map((n) => String(n).padStart(2, "0")).join(":");
const coords = (x, y) => `${x.toFixed(1)} m east, ${y.toFixed(1)} m north`;

function FrameDetails({ replay, state, point, events }) {
  const [glider, setGlider] = useState(0);
  const { delivered, contributing, plume, glider: vehicle, error, recovery } = replay.inspect(glider);
  const run = patterns.find(([key]) => key === state.mobile)[1];
  return <details className="replay-inspector" id="recorded-details">
    <summary>Inspect the recorded sample at {time(point)}</summary>
    <label>Glider <select aria-label="Glider" value={glider} onChange={(event) => setGlider(Number(event.target.value))}>
      {Array.from({length: 6}, (_, i) => <option key={i} value={i}>{gliderName(i)} · {i < 3 ? "West" : "East"} group</option>)}
    </select></label>
    <p><strong>{run} at {time(point)}.</strong> True plume center: {coords(...plume)}. This send slot recorded {delivered} successful {delivered === 1 ? "delivery" : "deliveries"} between groups.</p>
    <p>Median west-group plume error: <strong>{error}</strong>. Included: {contributing.length ? contributing.join(", ") : "none"} ({contributing.length} of 3). Recovery: {recovery}.</p>
    <dl>
      <div><dt>{gliderName(glider)} position</dt><dd>{coords(vehicle.x, vehicle.y)} · {vehicle.depth.toFixed(1)} m depth</dd></div>
      <div><dt>Plume estimate</dt><dd>{vehicle.estimateX === null ? "No estimate in this sample" : coords(vehicle.estimateX, vehicle.estimateY)}</dd></div>
      <div><dt>Observation ages</dt><dd>Not recorded in this replay.</dd></div>
    </dl>
    {replay.firstNewWest && <>
      <p><button type="button" onClick={() => { replay.select("partition"); replay.seek(replay.firstNewWest.second); }}>Jump to the first new west readings at {time(replay.firstNewWest.second)}</button></p>
      <p>In the blackout run this is the first recorded east-to-west send slot after contact returns with new readings accepted. {events} The replay records delivery outcomes and counts, not precise arrival times, reading values or packet bytes. The recorded pairing with recovery does not establish which message caused it.</p>
    </>}
  </details>;
}

function ReplayControls({ replay }) {
  const state = useSyncExternalStore(replay.subscribe, replay.snapshot);
  const { second, camera, playing, mobile, rate } = state;
  const [presenting, setPresenting] = useState(false);
  const [copy, setCopy] = useState({text: "", url: ""});
  useEffect(() => {
    document.body.classList.add("react-replay");
    return () => document.body.classList.remove("react-replay");
  }, []);
  useEffect(() => {
    document.body.toggleAttribute("data-replay-presenting", presenting);
    if (!presenting) return;
    const leave = (event) => { if (event.key === "Escape" && !event.defaultPrevented) setPresenting(false); };
    document.addEventListener("keydown", leave);
    return () => {
      document.removeEventListener("keydown", leave);
      document.body.removeAttribute("data-replay-presenting");
    };
  }, [presenting]);
  const point = sampleSecond(second);
  const eventStops = replay.firstNewWest
    ? [...stops.slice(0, -1), [replay.firstNewWest.second, "First new west readings"], stops.at(-1)]
    : stops;
  const nearest = eventStops.reduce((best, entry) => Math.abs(entry[0] - second) < Math.abs(best[0] - second) ? entry : best);
  const linkEvent = replay.firstNewWest?.contacts.map(([from, to, , count]) =>
    `${gliderName(from)} → ${gliderName(to)}: ${count}`).join("; ");
  const bevy = document.body.classList.contains("bevy-replay");
  async function copyMoment() {
    const url = replayUrl(location.href, state).href;
    try {
      await navigator.clipboard.writeText(url);
      setCopy({text: "Moment link copied.", url: ""});
    } catch {
      setCopy({text: "Select and copy this moment link.", url});
    }
  }
  function keyboard(event) {
    if (event.target !== event.currentTarget || event.altKey || event.ctrlKey || event.metaKey) return;
    const key = event.key.toLowerCase();
    if (key === " ") replay.play();
    else if (key === "[" || key === "]") replay.seek(stepSample(second, key === "[" ? -1 : 1));
    else if (key === "j" || key === "l") {
      const match = key === "j" ? eventStops.findLast(([at]) => at < second) : eventStops.find(([at]) => at > second);
      if (match) replay.seek(match[0]);
    } else return;
    event.preventDefault();
  }
  return <>
    {createPortal(<>
      <ToggleGroup className="replay-camera-toggle" aria-label="Camera"
        value={[camera]} onValueChange={([mode]) => { if (mode) replay.camera(mode); }}>
        {modes.map(([mode, label]) => <Toggle key={mode} value={mode}>{label}</Toggle>)}
      </ToggleGroup>
      <ToggleGroup className="replay-mobile-tabs replay-recording-toggle" aria-label="Recording to inspect"
        value={[mobile]} onValueChange={([pattern]) => { if (pattern) replay.select(pattern); }}>
        {patterns.map(([pattern, label]) => <Toggle key={pattern} value={pattern}
          aria-controls={`${bevy ? "bevy-scene" : pattern} recorded-details`}>{label}</Toggle>)}
      </ToggleGroup>
    </>, document.getElementById("replay-recording-controls-v2"))}
    {createPortal(camera === "top" ? <span className="north-marker" aria-label="In top view, north points down the screen">N ↓</span> : null,
      document.getElementById("replay-compass"))}
    {createPortal(<FrameDetails replay={replay} state={state} point={point}
      events={linkEvent ? "New observations accepted by receiver: " + linkEvent + "." : ""} />, document.getElementById("replay-inspector"))}
    <div className="react-replay-controls" aria-label="Replay controls" tabIndex={0}
      aria-keyshortcuts="Space [ ] J L" aria-describedby="replay-keyboard-help" onKeyDown={keyboard}>
      <div className="react-replay-actions">
        <Button className="replay-play" onClick={replay.play}>
          <span aria-hidden="true">{playing ? "Ⅱ" : "▶︎"}</span> {playing ? "Pause" : second === duration ? "Replay" : "Play"}
        </Button>
        <time aria-label={`Playback time ${time(second)} of ${time(duration)}`}>{time(second)} <span className="replay-duration">/ {time(duration)}</span></time>
        <Menu.Root>
          <Menu.Trigger className="replay-jump" aria-label="Jump to event"
            aria-description={`Nearest event: ${nearest[1]} at ${time(nearest[0])}`}>
            Jump to <span aria-hidden="true">▾</span>
            <small aria-hidden="true">{nearest[1] === "First new west readings" ? "New readings" : nearest[1] === "Blackout starts" ? "Blackout" : nearest[1]} · {time(nearest[0])}</small>
          </Menu.Trigger>
          <Menu.Portal>
            <Menu.Positioner sideOffset={5} align="end" className="replay-jump-positioner">
              <Menu.Popup className="replay-jump-menu">
                {eventStops.map(([at, label]) => <Menu.Item key={at} onClick={() => replay.seek(at)}>
                  {label} <span>{time(at)}</span>
                </Menu.Item>)}
              </Menu.Popup>
            </Menu.Positioner>
          </Menu.Portal>
        </Menu.Root>
      </div>
      <Slider.Root value={second} min={0} max={duration} step={1} onValueChange={replay.seek}>
        <Slider.Control className="replay-range">
          <Slider.Track className="replay-range-track">
            <Slider.Indicator className="replay-range-fill" />
            {eventStops.slice(1, -1).map(([at, label]) => <span key={at} className="replay-mark" aria-hidden="true"
              title={label + " " + time(at)} style={{ left: (100 * at / duration) + "%" }} />)}
          </Slider.Track>
          <Slider.Thumb className="replay-range-thumb" aria-label="Simulation time" aria-valuetext={time(second)} />
        </Slider.Control>
      </Slider.Root>
      <details className="replay-tools">
        <summary><span>Speed {rate}×, step, share</span><span className="sample-time">Score sample <time>{time(point)}</time></span></summary>
        <div className="replay-tool-actions">
          <label>Speed <select aria-label="Playback speed" value={rate} onChange={event => replay.speed(Number(event.target.value))}>
            {playbackRates.map(value => <option key={value} value={value}>{value}×{value === 1 ? " real time" : ""}</option>)}
          </select></label>
          <Button onClick={() => replay.seek(stepSample(second, -1))} disabled={second === 0}>−10 s sample</Button>
          <Button onClick={() => replay.seek(stepSample(second, 1))} disabled={second === duration}>+10 s sample</Button>
          <Button onClick={copyMoment}>Copy moment link</Button>
          <Button aria-pressed={presenting} onClick={() => setPresenting(!presenting)}>{presenting ? "Exit presentation" : "Present"}</Button>
        </div>
        <p id="replay-keyboard-help">Focus the player: Space plays or pauses, [ and ] step samples, J and L jump events. Esc exits presentation.</p>
        <p role="status">{copy.text}</p>
        {copy.url && <label>Moment link <input readOnly value={copy.url} onFocus={event => event.target.select()} /></label>}
      </details>
    </div>
  </>;
}

let mounted = false;
function boot() {
  if (mounted || !window.shoalReplay) return;
  const target = document.getElementById("replay-controls-v2");
  if (!target) return;
  mounted = true;
  createRoot(target).render(<ReplayControls replay={window.shoalReplay} />);
}
window.addEventListener("shoal-replay-ready", boot);
boot();
