# Source links for whale-watch verification

Moving a Rust test must not invalidate the verification chapter. The Pages build shall resolve each named witness against the checked-out Rust example and link to that test declaration at the build revision.

## Acceptance checks

- The chapter names all seven witnesses. Published links point to their unique Rust test declarations.
- Inserting lines before a witness moves the published link with the test. Missing or duplicate test declarations fail the build rather than producing a wrong link.
- Ordinary source links retain their existing behavior. A source link identifies the test but does not certify that it ran; the separate deadline receipt records one execution.
