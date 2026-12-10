//! Bevy renderer for the public reconnect recording. No simulation logic runs here.
#![cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]

use serde::Deserialize;

const LAST_SECOND: f32 = 3_600.0;
const SLOT_SECONDS: f32 = 10.0;
const GLIDERS: usize = 6;

#[derive(Deserialize)]
struct Recordings {
    partition: Recording,
    independent: Recording,
}

#[derive(Deserialize)]
struct Recording {
    frames: Vec<Frame>,
    recovery_s: Option<u32>,
}

#[derive(Deserialize)]
struct Frame(f32, f32, [Glider; GLIDERS], Vec<Contact>);

#[derive(Deserialize)]
struct Glider(f32, f32, f32, Option<f32>, Option<f32>);

#[derive(Deserialize)]
struct Contact(usize, usize, u8, u8);

impl Recordings {
    fn parse(source: &str) -> Result<Self, String> {
        let recordings: Self = serde_json::from_str(source).map_err(|err| err.to_string())?;
        for run in [&recordings.partition, &recordings.independent] {
            if run.frames.len() != 361 {
                return Err("Expected 361 recorded slots".into());
            }
            if run.frames.iter().any(Frame::invalid) {
                return Err("Invalid estimate or contact in recording".into());
            }
        }
        Ok(recordings)
    }

    fn recording(&self, independent: bool) -> &Recording {
        if independent {
            &self.independent
        } else {
            &self.partition
        }
    }
}

fn slot(seconds: f32) -> usize {
    (seconds.clamp(0.0, LAST_SECOND) / SLOT_SECONDS) as usize
}

impl Frame {
    fn invalid(&self) -> bool {
        self.2.iter().any(|g| g.3.is_some() != g.4.is_some())
            || self
                .3
                .iter()
                .any(|c| c.0 >= GLIDERS || c.1 >= GLIDERS || c.2 > 1)
    }

    fn west_error(&self) -> (Option<f32>, usize) {
        let mut errors: Vec<f32> = self.2[..3]
            .iter()
            .filter_map(|g| Some((g.3? - self.0).hypot(g.4? - self.1)))
            .collect();
        errors.sort_by(f32::total_cmp);
        let median = match errors.as_slice() {
            [a] => Some(*a),
            [a, b] => Some((a + b) / 2.0),
            [_, b, _] => Some(*b),
            _ => None,
        };
        (median, 3 - errors.len())
    }
}

#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_recording_preserves_the_split_and_recovery() {
        let data = Recordings::parse(include_str!("../reconnect-replay.json"))
            .expect("the shared browser recording should be valid");
        let split = data.recording(false);
        let scattered = data.recording(true);
        assert_eq!(split.frames.len(), 361);
        assert_eq!(slot(1_200.0), 120);
        assert!(
            split.frames[slot(1_200.0)].0 - split.frames[slot(1_190.0)].0 > 3_000.0,
            "the recorded plume jumps east at minute 20"
        );
        assert_eq!(split.recovery_s, Some(40));
        assert_eq!(scattered.recovery_s, Some(0));
        assert_eq!(slot(3_600.0), 360);
        assert!(
            split.frames[slot(2_390.0)].3.iter().all(|c| c.2 == 0),
            "no successful cross-group delivery before reconnect"
        );
        assert!(split.frames.iter().any(|f| f.3.iter().any(|c| c.3 > 0)));
        assert_ne!(
            split.frames[240].west_error(),
            scattered.frames[240].west_error()
        );
        assert!(split.frames[0].2[0].2 >= 0.0 && split.frames[0].2[0].0 >= 0.0);
        assert!(split.frames[0].2[0].1 >= 0.0);
    }

    #[test]
    fn malformed_and_truncated_recordings_are_rejected() {
        assert!(Recordings::parse("{}").is_err());
        let empty = r#"{"partition":{"frames":[]},"independent":{"frames":[]}}"#;
        assert!(Recordings::parse(empty).is_err());
    }
}
