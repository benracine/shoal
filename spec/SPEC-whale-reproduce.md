# Reproduce the whale-watch result

A reviewer should be able to repeat the published experiment without opening a viewer or building Pages.

- The local launcher prints the deadline and all six evidence-ready times from an independent audit. It checks them against the reviewed baseline before moving files into place. The Pages build uses that same launcher and additionally requests all three native recordings.
- A separate release check accepts files already downloaded from Pages. It rejects a receipt for a different checkout and a hosted ledger whose digest differs from the receipt. It independently audits both ledgers and compares the six times and deadline. Native recording bytes are not part of the comparison.
- Launch failure, a changed expected time, a receipt for another revision, and a changed hosted ledger must fail rather than printing a successful result. The fixed runs and their event ledger are unchanged.

Verification: run the launcher from a fresh checkout; compare against the matching Pages release and exercise rejection cases in automated tests.
