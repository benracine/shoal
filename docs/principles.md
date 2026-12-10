# Principles

For a change to simulation behavior, write down what should happen, test it, and make it visible in the replay. The [requirements](../requirements/) connect expected behavior to the tests that check it.

## The loop

```mermaid
flowchart TD
    spec["Spec and requirements"] --> code["Code"]
    code --> proof["Tests and trace"]
    proof --> story["Rerun playback"]
    story --> next["Roadmap next item"]
    next --> spec
```

## Development rules

- **Spec before code.** For anything larger than a one-line fix, update the written spec and the StrictDoc requirements it implies before changing behavior. Docs and requirements are the source of truth; code follows.
- **Requirements move with tests.** An `Implemented` requirement cites a test. Change the requirement and the test in the same commit. `just reqs` fails when the link breaks.
- **Deterministic simulation.** One seeded RNG, integer sim time, ordered collections. Protocol code is sans-IO: it takes events and "now" and returns messages; it never opens sockets, clocks, or threads. The same seed and config replay the same log.
- **Playback.** When behavior changes, show it in the default Rerun layout. Only the simulator writes the recording.
- **Scope.** Work through the [roadmap](roadmap.md) in order. Leave deferred items alone unless the roadmap calls for them.
- **Plain English on the product surface.** Reader-facing pages use complete sentences. A technical term earns its place when a plain word would be wrong, then gets a short gloss on first use.
- **One fact, one home.** Physics numbers live in research notes, normative "shall" statements in requirements, big design choices in decisions, and the crate map in architecture.

## Assurance

The project uses property tests and links individual StrictDoc requirements to hazards, components, and Rust tests. Run `just ci` to run the checks GitHub Actions uses.
