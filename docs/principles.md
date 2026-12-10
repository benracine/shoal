# Principles

How we specify, build, prove, and defer. Read this after the packing lesson ([Overview](overview.md) through [Architecture](architecture.md)); it frames [Requirements](../requirements/) and the rest of the appendix.

## The loop

Work moves in one direction: write what should be true, implement against that, prove it with tests and a replay you can watch, then cut or defer what is not on the [roadmap](roadmap.md).

```mermaid
flowchart TD
    spec["Spec and requirements"] --> code["Code"]
    code --> proof["Tests and trace"]
    proof --> story["Rerun playback"]
    story --> next["Roadmap next item"]
    next --> spec
```

## Rules we actually keep

- **Spec before code.** For anything larger than a one-line fix, update the written spec and the StrictDoc requirements it implies before changing behavior. Docs and requirements are the source of truth; code follows.
- **Requirements move with tests.** An `Implemented` requirement cites a test. Change the requirement and the test in the same commit. `just reqs` fails when the link breaks.
- **Deterministic simulation.** One seeded RNG, integer sim time, ordered collections. Protocol code is sans-IO: it takes events and "now" and returns messages; it never opens sockets, clocks, or threads. The same seed and config replay the same log.
- **Rerun tells the story.** A change is not done until its state appears in playback, with a blueprint a viewer does not have to rearrange. Logging lives only in the simulator crate.
- **Roadmap order, deferred stays cut.** Work the [roadmap](roadmap.md) in order. Do not start items listed as deferred in [architecture](architecture.md) unless the roadmap already names a thin foothold.
- **Plain English on the product surface.** Reader-facing pages use complete sentences. A technical term earns its place when a plain word would be wrong, then gets a short gloss on first use.
- **One fact, one home.** Physics numbers live in research notes, normative "shall" statements in requirements, big design choices in decisions, and the crate map in architecture.

## Assurance

Property tests (proptest) and StrictDoc leaves traced to hazards, design components, and Rust tests are the foothold. `just ci` is the same gate GitHub Actions runs. Heavier proof and mutation testing stay deferred until the roadmap pulls them forward.
