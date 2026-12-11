# Reconnect evidence on the landing page

Show the 40:00 comparison before starting a viewer. Use the existing seed-1 paired recording, the median plume error among the west gliders with an estimate, and one still from the JavaScript replay. The page should make clear that this is one simulated pair, not a field result. Open that replay at 40:00 from the main link.

The landing page shall not download a renderer or recording until someone opens it. Rerun remains available in the disclosure below the comparison. An explicit time bookmark or reference replay link shall still open the correct Rerun recording. Keep the shared renderer links and the existing keyboard and swipe path.

## Refresh the still

Serve the built site on a local HTTP server. With Playwright installed, set `SHOAL_PUBLIC_PREVIEW` to the site URL and `SHOAL_CAPTURE_DIR` to an existing scratch directory, and run `node scripts/check_replay_landing_browser.cjs`. It checks the replay time and both scores before capturing the canvases. Crop the same rectangle from each capture, then put the fleet split on the left:

```sh
convert "$SHOAL_CAPTURE_DIR/partition.png" "$SHOAL_CAPTURE_DIR/independent.png" \
  -crop 550x248+14+119 +repage +append -resize 960x -strip -quality 84 site/reconnect-40m.webp
```
