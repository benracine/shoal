//! Assemble the evidence shore may review, independently of transport or UI.

#![expect(
    clippy::redundant_pub_crate,
    reason = "the example module is private and its parent consumes the evidence types"
)]

use std::collections::BTreeMap;

/// Maximum elapsed seconds between the earliest and latest calls in a group.
const WINDOW_S: u32 = 15 * 60;
/// Number of complete distinct calls required from one observer.
const MIN_CALLS: usize = 3;
/// Fixed bound on distinct records retained in a watch.
const MAX_RECORDS: usize = 64;

/// Original observer and call identifier; forwarding does not change either.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CallId {
    /// Listening vehicle, not the transmitting relay.
    pub(crate) source: u8,
    /// Sequence local to that vehicle for this watch.
    pub(crate) sequence: u16,
}

/// The two halves of a modeled fixed-size call-shape record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Half {
    /// Early section of the pitch contour.
    Start([u16; 4]),
    /// Later section of the pitch contour.
    End([u16; 4]),
}

/// A fragment as received at shore with its immutable original metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Piece {
    /// The original source and identifier.
    pub(crate) id: CallId,
    /// Source observation time, seconds within this watch.
    pub(crate) observed_s: u32,
    /// One part of the review data.
    pub(crate) half: Half,
}

/// Result of handling one received fragment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Receipt {
    /// Previously unseen valid payload.
    Added,
    /// Same source ID and same already accepted data.
    Duplicate,
    /// Metadata or payload disagrees with a prior fragment.
    Conflict,
    /// The fixed watch capacity is exhausted.
    Full,
}

/// A call may be partially received; neither half alone qualifies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Call {
    /// Observation time as reported by the original source.
    observed_s: u32,
    /// Early pitch values.
    start: Option<[u16; 4]>,
    /// Later pitch values.
    end: Option<[u16; 4]>,
}

impl Call {
    /// Accept a new part; do not overwrite data when a duplicate disagrees.
    fn receive(&mut self, piece: Piece) -> Receipt {
        if self.observed_s != piece.observed_s {
            return Receipt::Conflict;
        }
        let (slot, payload) = match piece.half {
            Half::Start(values) => (&mut self.start, values),
            Half::End(values) => (&mut self.end, values),
        };
        match *slot {
            Some(prior) if prior == payload => Receipt::Duplicate,
            Some(_) => Receipt::Conflict,
            None => {
                *slot = Some(payload);
                Receipt::Added
            }
        }
    }
}

/// Bounded receipt ledger for a single scientific watch.
#[derive(Debug, Default)]
pub(crate) struct Evidence {
    /// Partially or completely assembled records by original identity.
    calls: BTreeMap<CallId, Call>,
}

impl Evidence {
    /// Incorporate a received fragment without advancing receipt on an echo.
    pub(crate) fn receive(&mut self, piece: Piece) -> Receipt {
        if self.calls.len() >= MAX_RECORDS && !self.calls.contains_key(&piece.id) {
            return Receipt::Full;
        }
        self.calls
            .entry(piece.id)
            .or_insert(Call {
                observed_s: piece.observed_s,
                start: None,
                end: None,
            })
            .receive(piece)
    }

    /// True when one glider has sent three complete calls from one 15-minute window.
    pub(crate) fn ready(&self) -> bool {
        let mut by_source = BTreeMap::<u8, Vec<u32>>::new();
        for (id, call) in &self.calls {
            if call.start.is_some() && call.end.is_some() {
                by_source
                    .entry(id.source)
                    .or_default()
                    .push(call.observed_s);
            }
        }
        by_source.values_mut().any(|times| {
            times.sort_unstable();
            times.windows(MIN_CALLS).any(in_window)
        })
    }
}

/// Validate the inclusive observation window of exactly three sorted times.
const fn in_window(window: &[u32]) -> bool {
    let [first, _, last] = window else {
        return false;
    };
    last.saturating_sub(*first) <= WINDOW_S
}

#[cfg(test)]
mod tests {
    //! Independent witnesses for partial reports, duplicates and source time.
    use super::{CallId, Evidence, Half, Piece, Receipt};

    /// Construct one original call fragment, independent of the forwarding path.
    fn piece(source: u8, sequence: u16, observed_s: u32, half: Half) -> Piece {
        Piece {
            id: CallId { source, sequence },
            observed_s,
            half,
        }
    }

    /// Deliver both halves in reverse order to exercise out-of-order delivery.
    fn deliver(evidence: &mut Evidence, source: u8, sequence: u16, observed_s: u32) {
        assert_eq!(
            evidence.receive(piece(source, sequence, observed_s, Half::End([90; 4]))),
            Receipt::Added,
            "end section ought to be accepted first"
        );
        assert_eq!(
            evidence.receive(piece(source, sequence, observed_s, Half::Start([80; 4]))),
            Receipt::Added,
            "start section completes an existing call"
        );
    }

    /// Two complete calls and echoes do not count as three.
    /// @relation(R7.4, scope=function)
    #[test]
    fn only_complete_unique_calls_count() {
        let mut e = Evidence::default();
        deliver(&mut e, 2, 7, 300);
        deliver(&mut e, 2, 8, 500);
        let start = piece(2, 9, 600, Half::Start([80; 4]));
        assert_eq!(e.receive(start), Receipt::Added, "first fragment is new");
        assert_eq!(
            e.receive(start),
            Receipt::Duplicate,
            "second copy is an echo"
        );
        assert!(!e.ready(), "missing half must prevent readiness");
        assert_eq!(
            e.receive(piece(2, 9, 600, Half::End([90; 4]))),
            Receipt::Added,
            "new half completes the third call"
        );
        assert!(e.ready(), "all three calls are now complete");
    }

    /// Time-window boundaries are evaluated at observation, not receipt.
    /// @relation(R7.4, scope=function)
    #[test]
    fn inclusive_window_uses_observation_time() {
        for (last, expected) in [(1_000, true), (1_001, false)] {
            let mut e = Evidence::default();
            deliver(&mut e, 2, 3, last);
            deliver(&mut e, 2, 1, 100);
            deliver(&mut e, 2, 2, 500);
            assert_eq!(e.ready(), expected, "compare original call times");
        }
    }

    /// Two observers are not assumed to count different whales or distinct calls.
    /// @relation(R7.4, scope=function)
    #[test]
    fn observers_do_not_combine_counts() {
        let mut e = Evidence::default();
        deliver(&mut e, 2, 1, 100);
        deliver(&mut e, 2, 2, 200);
        deliver(&mut e, 3, 1, 300);
        assert!(!e.ready(), "each source falls short of three");
    }

    /// Metadata and content may not be overwritten by a conflicting fragment.
    /// @relation(R7.4, scope=function)
    #[test]
    fn same_id_does_not_retime_or_overwrite_a_call() {
        let mut e = Evidence::default();
        let initial = piece(2, 1, 101, Half::Start([80; 4]));
        assert_eq!(e.receive(initial), Receipt::Added, "initial record");
        assert_eq!(
            e.receive(piece(2, 1, 100, Half::End([90; 4]))),
            Receipt::Conflict,
            "wrong observation time"
        );
        assert_eq!(
            e.receive(piece(2, 1, 101, Half::Start([81; 4]))),
            Receipt::Conflict,
            "payload does not match the existing half"
        );
        assert_eq!(e.receive(initial), Receipt::Duplicate, "original remains");
    }

    /// Bounded memory still lets an already allocated record be completed.
    #[test]
    fn full_watch_keeps_receipts_for_known_calls() {
        let mut e = Evidence::default();
        for sequence in 0..64 {
            assert_eq!(
                e.receive(piece(2, sequence, 101, Half::Start([80; 4]))),
                Receipt::Added,
                "available record"
            );
        }
        assert_eq!(
            e.receive(piece(2, 64, 101, Half::Start([80; 4]))),
            Receipt::Full,
            "no allocation beyond capacity"
        );
        assert_eq!(
            e.receive(piece(2, 0, 101, Half::End([90; 4]))),
            Receipt::Added,
            "the known record can finish"
        );
    }
}
