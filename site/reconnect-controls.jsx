import React, { useEffect, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import { createPortal } from "react-dom";
import { Button } from "@base-ui/react/button";
import { Menu } from "@base-ui/react/menu";
import { Slider } from "@base-ui/react/slider";
import { Tabs } from "@base-ui/react/tabs";
import { Toggle } from "@base-ui/react/toggle";
import { ToggleGroup } from "@base-ui/react/toggle-group";
import "./reconnect-controls.css";

const duration = 3600;
const stops = [[0, "Start"], [300, "Blackout starts"], [1200, "Plume moves"], [2400, "Reconnect"]];
const modes = [["guided", "Guided"], ["top", "Top"], ["orbit", "Orbit"]];
const time = (s) => [Math.floor(s / 60), s % 60].map((n) => String(n).padStart(2, "0")).join(":");

function ReplayControls({ replay }) {
  const { second, camera, playing, mobile } = useSyncExternalStore(replay.subscribe, replay.snapshot);
  useEffect(() => {
    document.body.classList.add("react-replay");
    return () => document.body.classList.remove("react-replay");
  }, []);
  return <>
    {createPortal(<>
      <ToggleGroup className="replay-camera-toggle" aria-label="Camera"
        value={[camera]} onValueChange={([mode]) => { if (mode) replay.camera(mode); }}>
        {modes.map(([mode, label]) => <Toggle key={mode} value={mode}>{label}</Toggle>)}
      </ToggleGroup>
      <Tabs.Root className="replay-mobile-tabs" value={mobile} onValueChange={replay.select}>
        <Tabs.List aria-label="Recording">
          <Tabs.Tab value="partition">Fleet blackout</Tabs.Tab>
          <Tabs.Tab value="independent">Scattered loss</Tabs.Tab>
        </Tabs.List>
        <Tabs.Panel value="partition" className="sr-only">Showing the fleet blackout recording below.</Tabs.Panel>
        <Tabs.Panel value="independent" className="sr-only">Showing the scattered loss recording below.</Tabs.Panel>
      </Tabs.Root>
    </>, document.getElementById("react-recording-tabs"))}
    <div className="react-replay-controls" aria-label="Replay controls">
      <div className="react-replay-actions">
        <Button className="replay-play" onClick={replay.play}>
          <span aria-hidden="true">{playing ? "Ⅱ" : "▶︎"}</span> {playing ? "Pause" : "Play"}
        </Button>
        <time>{time(second)} <span className="replay-duration">/ {time(duration)}</span></time>
        <Menu.Root>
          <Menu.Trigger className="replay-jump" aria-label="Jump to event">Jump to <span aria-hidden="true">▾</span></Menu.Trigger>
          <Menu.Portal>
            <Menu.Positioner sideOffset={5} align="end" className="replay-jump-positioner">
              <Menu.Popup className="replay-jump-menu">
                {stops.map(([point, label]) => <Menu.Item key={point} onClick={() => replay.seek(point)}>
                  {label} <span>{time(point)}</span>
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
            {stops.slice(1).map(([point, label]) => <span key={point} className="replay-mark" aria-hidden="true"
              title={label + " " + time(point)} style={{ left: (100 * point / duration) + "%" }} />)}
          </Slider.Track>
          <Slider.Thumb className="replay-range-thumb" aria-label="Simulation time" aria-valuetext={time(second)} />
        </Slider.Control>
      </Slider.Root>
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
