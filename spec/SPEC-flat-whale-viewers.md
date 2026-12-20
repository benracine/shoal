# Flat whale replay views

A visitor should be able to switch renderers without looking below the replay or opening a second control. The timeline and the selected link condition belong to the experiment, not to a renderer.

- Put **Replay**, **Bevy**, and **Rerun** in one visible row beside the experiment controls on the homepage and the standalone replay. A single activation selects a view. Keep the comparison scores and playback controls present in all views.
- The tab row uses standard roving focus with arrows, Home, and End. A horizontal swipe starting on the row selects the neighboring view without touching the timeline, charts, or 3D canvas. Vertical scrolling and the site's higher-level navigation are not captured by this control.
- The basic replay loads by default; Bevy and Rerun load only on selection. Bevy follows the same case and clock. Rerun opens paused at the selected time; if there is no native recording for the selected case, say so before loading either engine or data. An embed failure must not hide the basic replay or reset the case/time.
- Preserve the public experiment artifacts and established URLs. Keep both verdicts and Play visible within 320 by 640 CSS pixels before any scroll.
- Verify both entry points, keyboard and touch behavior, case and clock persistence, and simulated engine failures in the Pages browser test. Verify the actual renderers in the deployed build before reporting them as working.

## Keep the comparison open

Show Replay, Bevy, and Rerun as peer views on the opening page. Place the visible comparison directly below the playback controls and tabs, before the secondary timeline shortcuts. Keep the link-condition picker visible without opening a disclosure. Switching views still preserves the current case and time, and the controls must fit at 320 px.
