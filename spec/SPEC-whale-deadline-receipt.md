# Whale-watch deadline test receipt

A requirement link identifies where to look. It does not show that the test ran for the build that produced the public recording. The Pages build shall produce a small receipt for one witness: the strict deadline boundary in R7.3, not the separate surface-fallback behavior.

## Acceptance checks

- The receipt identifies the actual checked-out commit, CI run and attempt, Rust toolchain, test profile and exact locked Cargo command. The recorded pass is for `tests::ship_deadline_is_exclusive` in the whale-watch example.
- The build invokes the exact test in the same checkout that generated and staged the replay. A successful process exit alone is insufficient: zero tests, a skipped or filtered witness, a failed run, or a result that names a different test must block publication.
- The byte digest of the audited input must match the staged recording. Missing or differing recordings, a dirty checkout, or a checkout from a different revision must block the receipt. Never import a saved test transcript from another run or reuse a receipt after a failed attempt.
- The build attaches the fresh harness transcript to its evidence artifacts and packages the JSON receipt with the same Pages output, without modifying the recording. Builds that do not package the whale study do not publish its receipt.

- A whale Pages build that emits a receipt links it from the verification chapter and pins generated source links to the same build revision. A build without the receipt does not advertise it.

This is a release build record for one test, not a claim that all of R7.3 was independently verified or that Shoal is qualified for operational use.
