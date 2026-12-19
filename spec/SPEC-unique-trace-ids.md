# Unique IDs in requirements source

The static trace check must reject a repeated requirement, hazard, or design ID. The error must identify both files, even when the duplicate is only proposed. It must not count an overwritten declaration as a clean trace.

Acceptance: the unmodified tree passes; adding a second declaration named R7 makes the checker fail and names its two files. The report calls source markers test citations because the checker does not execute their tests.
