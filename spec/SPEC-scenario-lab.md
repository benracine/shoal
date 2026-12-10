# Spec: Scenario Lab

Scenario Lab is a separate, local-first HTTP service and browser client for comparing the existing ocean-science runs. Its presets change the run length, not the model. It does not modify the default recording or GitHub Pages deployment.

- The client offers a one-hour quick run and the twelve-hour reference run. Users choose a set of unsigned 32-bit seeds, integer loss percentages, and frame-packing strategies. The service runs their Cartesian product in seed/loss/strategy order.
- Accept 1–12 distinct seeds, 1–6 distinct loss rates from 0 to 100%, and 1–3 distinct strategies. Reject a grid larger than 48 runs or 144 total simulated hours, and reject a request body larger than 8 KiB.
- Run two batches concurrently off the HTTP runtime, with up to six admitted unfinished jobs. Return 429 when full. POST returns a job ID immediately; GET by ID returns state or results. Keep at most 32 jobs in memory and evict the oldest finished job to make room. Reloading the page preserves the job ID; restarting the server does not preserve jobs.
- The result lists the resolved configuration, seed, packing strategy, loss rate, event-log digest, error, status age, tracking, and traffic for each run. Equal inputs yield equal results on the same build. The browser groups rows by strategy and loss rate and offers a CSV download.
- A run row can download an RRD recording made by the existing recorder from the same preset, seed, strategy, and loss rate. Batch requests do not automatically generate recordings or save data on disk. Allow one on-demand recording at a time.
- Bind to loopback by default. No authentication, durable jobs, public deploy, or new simulation models in this slice.
