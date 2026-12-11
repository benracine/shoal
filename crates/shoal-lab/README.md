# Scenario Lab

Run seed, packet-loss, and packing-strategy comparisons in a browser. The lab uses the same Rust simulation and Rerun recorder as Shoal's command-line tools. GitHub Pages serves static files and cannot run the Rust service. The lab runs separately.

## Start it

From the repository root:

```sh
cargo run --release --locked -p shoal-lab
```

Open [127.0.0.1:8787](http://127.0.0.1:8787). Quick runs last one simulated hour; reference runs use the twelve-hour scenario. Select seeds, loss percentages, and packing strategies. The same seeds are used across every selected condition. Each result row links to a recording you can open in the pinned Rerun viewer.

The comparison table reports the median of the individual runs' median plume errors for each strategy and loss rate. It does not pool individual observations across seeds. Download the CSV for the resolved scenario settings, per-run measurements, and event-log digests.

## HTTP API

The client and API are served together. The same workflow works with any HTTP client:

```sh
curl -i http://127.0.0.1:8787/api/runs \
  -H 'content-type: application/json' \
  -d '{"preset":"quick","seeds":[1,2,3],"loss_percent":[0,30],"strategies":["freshest_first","value_per_byte"]}'
```

Follow the response's `Location` header with a GET request. Its JSON `status` is `queued`, `running`, `complete`, `cancelling`, `cancelled`, or `failed`. A completed job includes a `batch` with the resolved settings and rows. Use `POST /api/recording` with one `preset`, `seed`, integer `loss_percent`, and `strategy` to download an RRD file.

Rules: up to 12 distinct unsigned 32-bit seeds, six distinct integer loss percentages from 0 to 100, and three distinct strategies. A grid can use at most 48 runs and 144 simulated hours. Up to six unfinished jobs are admitted, two run at once, and a full queue returns HTTP 429. There is one additional slot for recording generation. The JSON body limit is 8 KiB.

Reloading the page preserves the run ID in the URL. The service keeps up to 32 jobs in memory and evicts the oldest finished job as new jobs arrive. Restarting the service clears those jobs and results. Download anything you want to keep.

Use **Cancel batch** or `DELETE /api/runs/{id}` to stop a job. A queued batch is skipped; during a running batch, the current simulation case finishes before the worker stops. A canceled job has no partial results. If the queue was full when you canceled a waiting job, it can still return HTTP 429 until a worker skips that queue entry. A repeat cancellation is safe and leaves completed results intact. HTTP 204 acknowledges the request; poll the run until it leaves `cancelling` to confirm it has stopped.

Use **Copy settings URL** when you want to keep or share the inputs. The URL fills in the form but never runs it. **Reopen this local run** points to the service's temporary job record instead, and will stop working after a restart or eviction.

## Run it separately from Pages

```sh
cargo build --release --locked -p shoal-lab
# Use the target directory configured for your checkout.
SHOAL_LAB_ADDR=127.0.0.1:8787 /path/to/cargo-target/release/shoal-lab
```

The binary carries the browser assets with it. Keep it on loopback or behind an authenticated reverse proxy you operate; this first version has no login, public deployment, durable jobs, or per-user quotas.

## Try the walkthrough batch

Start the lab, then open [the walkthrough starter](http://127.0.0.1:8787/?preset=interview). It fills in eight one-hour runs: seeds 1 and 2, loss rates of 0% and 30%, and Freshest first versus Value per byte. Nothing runs until you click **Run batch**. Compare median plume error by loss rate, then change one input and run again. **Reset starter** restores the inputs without starting or discarding a run. A URL containing a run ID still opens that run on reload, even if it also contains the starter preset.

With the lab running and Playwright with Chromium installed locally, run `node scripts/check_walkthrough_browser.cjs` to check the walkthrough in desktop and phone layouts.
