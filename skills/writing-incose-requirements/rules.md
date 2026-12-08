# Requirement review checklist

Read this when reviewing a full set or when a statement keeps failing review.

## Individual requirement

| Characteristic | Ask |
| --- | --- |
| Necessary | If deleted, would a parent need go unmet? |
| Appropriate | Is it at the right level (need, system, component)? |
| Unambiguous | Could two engineers build different things from it? |
| Complete | Are trigger, subject, response, bound, and units all present? |
| Singular | Exactly one "shall", one behavior? |
| Feasible | Achievable in this project's 2-week scope and physics? |
| Verifiable | Can you write the assert right now? |
| Correct | Does it say what the source actually needs? |
| Conforming | EARS pattern, glossary terms, house style? |

## Set of requirements

| Characteristic | Ask |
| --- | --- |
| Complete | Does every hazard have an unwanted-behavior requirement? |
| Consistent | Do any two conflict, or use one term two ways? |
| Feasible | Can all P0s ship together in the timeline? |
| Comprehensible | Can a reviewer read L1 to leaf and follow the story? |
| Validatable | Would meeting all of them actually fulfill the mission? |

## Common defects and fixes

**Compound statement.**

> The fleet shall share observations and converge quickly.

Split, and bound the second:

> R4.1.1: When a vehicle records a plume observation, the vehicle shall
> include that observation in its next outgoing sync message.
>
> R4.1.2: While link dropout is at most 30 %, the fleet shall reach
> identical observation sets within 1 800 s of sim time after the last new
> observation, at the 95th percentile over 100 seeds. (Analysis)

**Solution in a system requirement.**

> The system shall use CRDTs for state.

Lift to the need at L2, push the design choice to L3:

> L2: When two vehicles exchange sync messages in any order, any number of
> times, both vehicles shall end with identical shared state.
>
> L3: The observation map merge shall be commutative, associative, and
> idempotent. (Test: proptest; Kani proof on bounded inputs)

**Unverifiable UI wish.**

> The console shall be easy to understand.

Make it observable:

> When a run is selected, the console shall display the run's fleet size,
> dropout rate, sync strategy, and convergence time without further input.
> (Test: component test against a fixture run)

**Escape clause.**

> The simulator should be deterministic where possible.

Remove the escape clause and state the observable property:

> Given the same seed and configuration, the simulator shall produce a
> byte-identical event log on each supported platform. (Test: run twice and
> on CI's Linux runner, compare hashes)

**Hidden condition.**

> The gateway shall forward vehicle status to shore.

State the trigger, the precondition, and the bound:

> When the gateway receives a vehicle status update and a satellite window
> is open, the gateway shall forward the latest status for that vehicle
> within the window, in at most 340 bytes per message.

## Glossary starters

Define these once, then use them identically: *vehicle*, *gateway*, *shore*,
*fleet*, *link* (acoustic, satellite, IP), *message*, *dropout*, *sim time*,
*wall time*, *shared state*, *observation*, *converged*, *staleness*, *run*,
*seed*, *recording*.
