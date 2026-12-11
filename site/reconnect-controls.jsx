import React, { useEffect, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import { createPortal } from "react-dom";
import { Button } from "@base-ui/react/button";
import { Slider } from "@base-ui/react/slider";
import { Tabs } from "@base-ui/react/tabs";
import "./reconnect-controls.css";

const stops = [[0, "Start"], [300, "Split · 05:00"], [1200, "Plume moves · 20:00"], [2400, "Reconnect · 40:00"]];
const time = (s) => [Math.floor(s / 60), s % 60].map((n) => String(n).padStart(2, "0")).join(":");

function ReplayControls({ replay }) {
  const { second, camera, playing, mobile } = useSyncExternalStore(replay.subscribe, replay.snapshot);
  useEffect(() => {
    document.body.classList.add("react-replay");
    return () => document.body.classList.remove("react-replay");
  }, []);
  return <>
    {createPortal(<Tabs.Root className="replay-mobile-tabs" value={mobile} onValueChange={replay.select}>
      <Tabs.List aria-label="Recording">
        <Tabs.Tab value="partition">Fleet split</Tabs.Tab>
        <Tabs.Tab value="independent">Scattered loss</Tabs.Tab>
      </Tabs.List>
      <Tabs.Panel value="partition" className="sr-only">Showing the fleet split recording below.</Tabs.Panel>
      <Tabs.Panel value="independent" className="sr-only">Showing the scattered loss recording below.</Tabs.Panel>
    </Tabs.Root>, document.getElementById("react-recording-tabs"))}
    <div className="react-replay-controls" aria-label="Replay controls">
      <div className="react-replay-actions">
        <Button onClick={replay.play} aria-pressed={playing}>{playing ? "Pause" : "Play"}</Button>
        <Button onClick={() => replay.camera("guided")} aria-pressed={camera === "guided"}>Guided camera</Button>
        <Button onClick={() => replay.camera(camera === "top" ? "guided" : "top")} aria-pressed={camera === "top"}>Top view</Button>
        <time>{time(second)}<span className="replay-duration"> / 60:00</span></time>
      </div>
      <Slider.Root value={second} min={0} max={3600} step={1} onValueChange={replay.seek}>
        <Slider.Control className="replay-range">
          <Slider.Track className="replay-range-track"><Slider.Indicator className="replay-range-fill" /></Slider.Track>
          <Slider.Thumb className="replay-range-thumb" aria-label="Simulation time" aria-valuetext={time(second)} />
        </Slider.Control>
      </Slider.Root>
      <div className="react-replay-actions" role="group" aria-label="Jump to an event">
        {stops.map(([second, label]) => <Button key={second} onClick={() => replay.seek(second)}>{label}</Button>)}
      </div>
    </div>
  </>;
}

let mounted = false;
function boot() {
  if (mounted || !window.shoalReplay) return;
  const target = document.getElementById("react-controls");
  if (!target) return;
  mounted = true;
  createRoot(target).render(<ReplayControls replay={window.shoalReplay} />);
}
window.addEventListener("shoal-replay-ready", boot);
boot();
