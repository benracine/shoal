//! Select an endpoint for the close-up from the currently recorded delivery.

/// Evidence uses category 2 in the replay-to-WASM interface. The lowest node
/// number wins because shore (0) is the most useful destination to frame.
pub(crate) fn evidence_receiver(sender: u8, listeners: u8, category: u8) -> Option<u8> {
    if category != 2 || sender > 3 {
        return None;
    }
    (0_u8..4).find(|id| *id != sender && listeners & (1 << id) != 0)
}

/// A presentation-only sweep. Both comparison arms use the same path and
/// phase for a given glider. It has no effect on recorded modem contacts.
pub(crate) fn glide_offset(node: usize, second: f32) -> [f32; 3] {
    let phase = match node {
        1 => 0.0,
        2 => 1.9,
        3 => 3.8,
        _ => return [0.0; 3],
    };
    let angle = second * (core::f32::consts::TAU / 1_080.0) + phase;
    let (sin, cos) = angle.sin_cos();
    [0.34 * cos, 0.24 * sin, 0.54 * sin]
}

#[cfg(test)]
mod tests {
    use super::{evidence_receiver, glide_offset};

    #[test]
    fn shore_stays_put_and_each_glider_visibly_changes_position() {
        assert_eq!(glide_offset(0, 0.0), glide_offset(0, 270.0));
        for glider in 1..4 {
            let a = glide_offset(glider, 900.0);
            let b = glide_offset(glider, 1_170.0);
            let distance_squared: f32 = a.into_iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum();
            assert!(distance_squared > 0.16, "glider {glider} barely moves");
        }
    }

    #[test]
    fn seeking_back_reconstructs_the_same_pose() {
        let before = glide_offset(3, 2_270.25);
        assert_ne!(before, glide_offset(3, 2_270.75));
        assert_eq!(before, glide_offset(3, 2_270.25));
    }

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
