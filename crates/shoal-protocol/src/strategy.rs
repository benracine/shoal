//! Sending strategies: what goes in a frame when there is room for four
//! observations and the vehicle knows thousands.

/// How a vehicle chooses which observations to send in its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Strategy {
    /// Cycle through every held observation in a fixed order.
    RoundRobin,
    /// Send the newest observations.
    FreshestFirst,
    /// Send what most improves the peers' estimates per byte, given what
    /// the sender believes each peer already holds.
    ValuePerByte,
}

impl Strategy {
    /// Every strategy, baselines first.
    pub const ALL: [Self; 3] = [Self::RoundRobin, Self::FreshestFirst, Self::ValuePerByte];

    /// Snake-case name for paths, columns, and the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::RoundRobin => "round_robin",
            Self::FreshestFirst => "freshest_first",
            Self::ValuePerByte => "value_per_byte",
        }
    }

    /// Human-readable name for charts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RoundRobin => "Round-robin",
            Self::FreshestFirst => "Freshest-first",
            Self::ValuePerByte => "Value per byte",
        }
    }

    /// The strategy whose [`Strategy::name`] is `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::Strategy;

    #[test]
    fn names_round_trip() {
        for s in Strategy::ALL {
            assert_eq!(Strategy::from_name(s.name()), Some(s), "{s:?}");
        }
        assert_eq!(Strategy::from_name("loudest"), None, "unknown names fail");
    }
}
