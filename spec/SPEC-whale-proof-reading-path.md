# Read and follow the whale-watch proof

## Problem

The verification chapter's two-column table hides the explanation to the right on a phone. The API page leads with ocean and plume types without showing where the flagship's command routing, call reassembly, or replay export are implemented.

## Scope

Make the existing proof easier to read. Keep the simulation, recorded runs, acceptance rules, and requirement identifiers unchanged. The API still embeds native crate documentation; the whale watch is a Rust example, not a library API.

## Acceptance

- At 320 px and 390 px, a reader can read all four requirement explanations without horizontal panning. Each explanation has its original formal requirement link and a link to each named source test.
- At desktop width, the requirement and source links stay visible in sequence, and the chapter still links to the recording audit and explains what the tests cannot establish.
- The flagship API route shows three direct source links: how a glider applies an order and shore learns about it, how shore reassembles and counts call evidence, and how the run is exported to Rerun. It links back to the verification chapter and does not describe these links as evidence from an exact release build.
- The native crate switcher still opens the selected crate inside the API page. When whale-watch pages are not staged, the API does not link to an unpublished verification chapter.

## Contents after the study

The whale-watch reading path remains mission and findings, message flow, then verification. The archive lists the older studies before their supporting plume-model chapters. The model chapters explain what the gliders know, how a run is set up, and how one measurement flows through Rust before presenting the frame-packing results. Existing chapter and archive links stay valid. The contents page, mdBook sidebar, and arrow navigation reflect this order; verification still leads directly to API.
