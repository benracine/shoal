//! Select an endpoint for the close-up from the currently recorded delivery.

/// Evidence uses category 2 in the replay-to-WASM interface. The lowest node
/// number wins because shore (0) is the most useful destination to frame.
pub(crate) fn evidence_receiver(sender: u8, listeners: u8, category: u8) -> Option<u8> {
    if category != 2 || sender > 3 {
        return None;
    }
    (0_u8..4).find(|id| *id != sender && listeners & (1 << id) != 0)
}

#[cfg(test)]
mod tests {
    use super::evidence_receiver;

    #[test]
    fn focus_prefers_a_recorded_shore_delivery() {
        assert_eq!(evidence_receiver(1, 0b0101, 2), Some(0));
        assert_eq!(evidence_receiver(3, 0b0100, 2), Some(2));
    }

    #[test]
    fn focus_does_not_follow_non_evidence_or_missing_delivery() {
        assert_eq!(evidence_receiver(3, 0b0100, 1), None);
        assert_eq!(evidence_receiver(3, 0, 2), None);
        assert_eq!(evidence_receiver(3, 0b1000, 2), None);
        assert_eq!(evidence_receiver(7, 0b0001, 2), None);
    }
}
