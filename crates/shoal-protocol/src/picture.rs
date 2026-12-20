//! The shared picture: a grow-only map of plume observations plus a
//! last-writer-wins position register per vehicle.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// A vehicle's index within the fleet.
pub type VehicleId = u8;

/// Sim time in whole 10-second ticks: the slot length, so every slot and
/// sample time is exact. Fits 7.5 days in two bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp(pub u16);

impl Stamp {
    /// Seconds per tick.
    pub const TICK_S: u32 = 10;

    /// The stamp at or before `secs`; saturates past the two-byte range.
    #[must_use]
    pub fn from_secs(secs: u32) -> Self {
        let ticks = secs.checked_div(Self::TICK_S).unwrap_or_default();
        Self(u16::try_from(ticks).unwrap_or(u16::MAX))
    }

    /// Seconds since the start of the run.
    #[must_use]
    pub fn secs(self) -> u32 {
        u32::from(self.0).saturating_mul(Self::TICK_S)
    }

    /// Seconds from `self` until `now`, or zero if `now` is earlier.
    #[must_use]
    pub fn age_secs(self, now: Self) -> u32 {
        now.secs().saturating_sub(self.secs())
    }
}

/// Identifies one observation fleet-wide: who took it, and when. Each
/// vehicle samples at most once per stamp, so keys never collide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObsKey {
    /// The vehicle that took the sample.
    pub origin: VehicleId,
    /// When it was taken.
    pub stamp: Stamp,
}

/// One plume detection, quantized exactly as it travels on the wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Obs {
    /// East grid cell; see [`crate::Grid`].
    pub x: u8,
    /// North grid cell.
    pub y: u8,
    /// Log-scale concentration; see [`crate::level`].
    pub level: u8,
}

/// Where a vehicle was, and when. Only the vehicle itself writes its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Status {
    /// When the position was taken.
    pub stamp: Stamp,
    /// East grid cell.
    pub x: u8,
    /// North grid cell.
    pub y: u8,
}

/// One vehicle's copy of the shared observations and last reported positions.
///
/// Replaying an observation does not add a second copy. Positions update
/// only on a strictly newer stamp; conflicting positions with the same
/// stamp keep whichever arrived first. The simulator assumes one position
/// report per vehicle per stamp.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    /// Every detection this vehicle has heard of.
    obs: BTreeMap<ObsKey, Obs>,
    /// The newest status heard from each vehicle.
    status: BTreeMap<VehicleId, Status>,
}

impl Picture {
    /// Adds an observation; returns whether the key was new. Conflicting
    /// values for one key cannot occur in the sim, but if they did, every
    /// replica would keep the greater one and still converge.
    pub fn insert_obs(&mut self, key: ObsKey, obs: Obs) -> bool {
        match self.obs.entry(key) {
            Entry::Vacant(slot) => {
                let _: &mut Obs = slot.insert(obs);
                true
            }
            Entry::Occupied(mut held) => {
                if obs > *held.get() {
                    let _: Obs = held.insert(obs);
                }
                false
            }
        }
    }

    /// Records `status` for vehicle `id` unless the held one is at least as
    /// new; returns whether it was accepted.
    pub fn update_status(&mut self, id: VehicleId, status: Status) -> bool {
        if self
            .status
            .get(&id)
            .is_some_and(|held| status.stamp <= held.stamp)
        {
            return false;
        }
        let _previous = self.status.insert(id, status);
        true
    }

    /// Merges everything `other` holds into `self`.
    pub fn merge(&mut self, other: &Self) {
        for (&key, &obs) in &other.obs {
            let _new = self.insert_obs(key, obs);
        }
        for (&id, &status) in &other.status {
            let _accepted = self.update_status(id, status);
        }
    }

    /// All observations, in key order.
    #[must_use]
    pub const fn observations(&self) -> &BTreeMap<ObsKey, Obs> {
        &self.obs
    }

    /// Observations from origins `0..origins` taken at or after `since`,
    /// grouped by origin, oldest first within each.
    pub fn recent(&self, origins: u8, since: Stamp) -> impl Iterator<Item = (&ObsKey, &Obs)> {
        (0..origins).flat_map(move |origin| {
            let from = ObsKey {
                origin,
                stamp: since,
            };
            let to = ObsKey {
                origin,
                stamp: Stamp(u16::MAX),
            };
            self.obs.range(from..=to)
        })
    }

    /// The newest status held for vehicle `id`.
    #[must_use]
    pub fn status(&self, id: VehicleId) -> Option<Status> {
        self.status.get(&id).copied()
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Obs, ObsKey, Picture, Stamp, Status};
    use proptest::collection::vec;
    use proptest::prelude::{Strategy, any, prop_assert, prop_assert_eq, proptest};

    /// Small key and value ranges, so generated pictures overlap and
    /// collide often.
    fn picture() -> impl Strategy<Value = Picture> {
        let obs = (0_u8..4, 0_u16..8, 0_u8..4, 0_u8..4, 0_u8..4);
        let status = (0_u8..4, 0_u16..8, any::<u8>(), any::<u8>());
        (vec(obs, 0..12), vec(status, 0..6)).prop_map(|(obs, status)| {
            let mut p = Picture::default();
            for (origin, t, x, y, level) in obs {
                let key = ObsKey {
                    origin,
                    stamp: Stamp(t),
                };
                let _new = p.insert_obs(key, Obs { x, y, level });
            }
            for (id, t, x, y) in status {
                let s = Status {
                    stamp: Stamp(t),
                    x,
                    y,
                };
                let _accepted = p.update_status(id, s);
            }
            p
        })
    }

    fn merged(a: &Picture, b: &Picture) -> Picture {
        let mut out = a.clone();
        out.merge(b);
        out
    }

    /// The observation map alone: R1.1.1 is about it, not the status
    /// registers, whose ties are settled by stamp uniqueness instead.
    fn obs_of(p: &Picture) -> Vec<(ObsKey, Obs)> {
        p.observations().iter().map(|(&k, &v)| (k, v)).collect()
    }

    // @relation(R1.1.1, scope=range_start)
    /// @relation(R1.1.1, scope=function)
    #[test]
    fn merge_commutes_smoke() {
        let a = Picture::default();
        let b = Picture::default();
        assert_eq!(obs_of(&merged(&a, &b)), obs_of(&merged(&b, &a)));
    }

    proptest! {
        /// @relation(R1.1.1, scope=function)
        #[test]
        fn merge_commutes(a in picture(), b in picture()) {
            prop_assert_eq!(obs_of(&merged(&a, &b)), obs_of(&merged(&b, &a)));
        }

        #[test]
        fn merge_associates(a in picture(), b in picture(), c in picture()) {
            let left = merged(&merged(&a, &b), &c);
            let right = merged(&a, &merged(&b, &c));
            prop_assert_eq!(obs_of(&left), obs_of(&right));
        }

        #[test]
        fn merge_is_idempotent(a in picture(), b in picture()) {
            let once = merged(&a, &b);
            prop_assert_eq!(obs_of(&merged(&once, &b)), obs_of(&once));
            prop_assert_eq!(obs_of(&merged(&a, &a)), obs_of(&a));
        }
    }
    // @relation(R1.1.1, scope=range_end)

    // @relation(R1.1.2, scope=range_start)
    /// @relation(R1.1.2, scope=function)
    #[test]
    fn stale_status_is_rejected_smoke() {
        let mut p = Picture::default();
        let newest = Status {
            stamp: Stamp(10),
            x: 1,
            y: 2,
        };
        assert!(p.update_status(3, newest));
        let stale = Status {
            stamp: Stamp(9),
            x: 9,
            y: 9,
        };
        assert!(!p.update_status(3, stale));
        assert_eq!(p.status(3), Some(newest));
    }

    proptest! {
        /// @relation(R1.1.2, scope=function)
        #[test]
        fn stale_status_is_rejected(held in 0_u16..100, back in 0_u16..100, x in any::<u8>()) {
            let mut p = Picture::default();
            let newest = Status { stamp: Stamp(held), x: 1, y: 2 };
            prop_assert!(p.update_status(3, newest), "first status is accepted");
            let stale = Status { stamp: Stamp(held.saturating_sub(back)), x, y: x };
            prop_assert!(!p.update_status(3, stale), "a status at or before the held one is rejected");
            prop_assert_eq!(p.status(3), Some(newest));
        }
    }
    // @relation(R1.1.2, scope=range_end)

    #[test]
    fn recent_skips_old_and_unlisted_origins() {
        let mut p = Picture::default();
        for (origin, t) in [(0, 1), (0, 9), (1, 5), (2, 9)] {
            let key = ObsKey {
                origin,
                stamp: Stamp(t),
            };
            let _new = p.insert_obs(key, Obs::default());
        }
        let got: Vec<(u8, u16)> = p
            .recent(2, Stamp(5))
            .map(|(k, _)| (k.origin, k.stamp.0))
            .collect();
        assert_eq!(got, [(0, 9), (1, 5)], "origins 0 and 1, stamps 5 and up");
    }

    #[test]
    fn stamp_round_trips_whole_ticks() {
        assert_eq!(Stamp::from_secs(3_600).secs(), 3_600, "an hour is exact");
        assert_eq!(Stamp::from_secs(19).secs(), 10, "rounds down to a tick");
        assert_eq!(Stamp(5).age_secs(Stamp(2)), 0, "never negative");
        assert_eq!(Stamp::from_secs(u32::MAX), Stamp(u16::MAX), "saturates");
    }
}
