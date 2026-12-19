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

type Point = [f32; 3];

const PLUME_MOVE: f32 = 1_200.0;

fn ocean(x: f32, north: f32, depth: f32) -> Point {
    [
        (x - 5_000.0) / 1_000.0,
        -depth / 250.0,
        (north - 5_000.0) / 1_000.0,
    ]
}

fn location(Glider(x, north, depth, _, _): &Glider) -> Point {
    ocean(*x, *north, *depth)
}

fn lerp(a: Point, b: Point, t: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn glider_position(run: &Recording, second: f32, i: usize) -> Point {
    let idx = slot(second);
    let a = location(&run.frames[idx].2[i]);
    let b = location(&run.frames[(idx + 1).min(run.frames.len() - 1)].2[i]);
    lerp(a, b, (second % SLOT_SECONDS) / SLOT_SECONDS)
}

fn plume_position(run: &Recording, second: f32) -> Point {
    // Frame the destination before the relocation. The marker still moves at
    // its recorded time, but the camera never chases it across the basin in a tick.
    let second = second.max(PLUME_MOVE);
    let idx = slot(second);
    let a = &run.frames[idx];
    let b = &run.frames[(idx + 1).min(run.frames.len() - 1)];
    lerp(
        ocean(a.0, a.1, 85.0),
        ocean(b.0, b.1, 85.0),
        (second % SLOT_SECONDS) / SLOT_SECONDS,
    )
}

#[derive(Clone, Copy)]
enum Subject {
    Fleet,
    Glider(usize),
    Plume,
}

struct Shot(f32, Subject, Point);

const SHOTS: [Shot; 13] = [
    Shot(0.0, Subject::Fleet, [6.0, 4.4, 8.0]),
    Shot(240.0, Subject::Glider(1), [-1.12, -0.20, 1.36]),
    Shot(320.0, Subject::Glider(1), [-1.00, -0.17, 1.42]),
    Shot(620.0, Subject::Glider(1), [0.15, -0.22, 1.62]),
    Shot(940.0, Subject::Glider(1), [1.17, -0.20, 1.22]),
    Shot(1_080.0, Subject::Fleet, [-1.1, 2.8, 6.1]),
    Shot(PLUME_MOVE, Subject::Plume, [-0.85, -0.85, 1.50]),
    Shot(1_750.0, Subject::Plume, [0.63, -0.83, 1.43]),
    Shot(2_120.0, Subject::Plume, [1.37, -0.79, 0.85]),
    Shot(2_400.0, Subject::Fleet, [-0.25, 3.5, 6.6]),
    Shot(2_680.0, Subject::Glider(4), [1.02, -0.20, 1.30]),
    Shot(3_260.0, Subject::Glider(4), [-0.64, -0.22, 1.47]),
    Shot(LAST_SECOND, Subject::Fleet, [-5.9, 4.4, 8.1]),
];

fn pose(shot: &Shot, run: &Recording, second: f32) -> (Point, Point) {
    let subject = match shot.1 {
        Subject::Fleet => [0.0, -0.62, 0.0],
        Subject::Glider(i) => glider_position(run, second, i),
        Subject::Plume => plume_position(run, second),
    };
    let mut eye = std::array::from_fn(|i| subject[i] + shot.2[i]);
    eye[1] = eye[1].max(-1.53); // Keep the lens above the floor grid during deep dives.
    (eye, subject)
}

fn guided(run: &Recording, second: f32) -> (Point, Point) {
    let second = second.clamp(0.0, LAST_SECOND);
    let pair = SHOTS
        .windows(2)
        .find(|pair| second <= pair[1].0)
        .unwrap_or(&SHOTS[SHOTS.len() - 2..]);
    let (a, b) = (&pair[0], &pair[1]);
    let t = (second - a.0) / (b.0 - a.0);
    let blend = t * t * (3.0 - 2.0 * t);
    let (from_a, to_a) = pose(a, run, second);
    let (from_b, to_b) = pose(b, run, second);
    (lerp(from_a, from_b, blend), lerp(to_a, to_b, blend))
}

#[cfg(any(target_arch = "wasm32", test))]
mod ridge;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
mod whale;
#[cfg(any(target_arch = "wasm32", test))]
mod whale_focus;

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

    fn distance(a: Point, b: Point) -> f32 {
        (a.into_iter()
            .zip(b)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f32>())
        .sqrt()
    }

    #[test]
    fn guided_camera_dives_and_keeps_its_subject_framed() {
        let data = Recordings::parse(include_str!("../reconnect-replay.json")).unwrap();
        for run in [&data.partition, &data.independent] {
            for (second, target) in [
                (300.0, glider_position(run, 300.0, 1)),
                (1_200.0, ocean(run.frames[120].0, run.frames[120].1, 85.0)),
                (1_750.0, plume_position(run, 1_750.0)),
                (3_260.0, glider_position(run, 3_260.0, 4)),
            ] {
                let (eye, look) = guided(run, second);
                assert!(eye[1] < 0.0 && distance(eye, look) < 2.1);
                assert!(distance(look, target) < 0.01);
            }
            let (eye, look) = guided(run, 2_400.0);
            assert!(distance(eye, look) > 6.0 && eye[1] > 2.0);
        }
    }

    #[test]
    fn guided_camera_does_not_jump_or_cross_the_floor() {
        let data = Recordings::parse(include_str!("../reconnect-replay.json")).unwrap();
        for run in [&data.partition, &data.independent] {
            let mut previous = guided(run, 0.0);
            for second in 1..=3_600 {
                let (eye, look) = guided(run, second as f32);
                assert!(eye[1] > -1.68 && distance(eye, look) > 0.9);
                assert!(distance(previous.0, eye) < 0.10, "eye at {second}");
                assert!(distance(previous.1, look) < 0.10, "look at {second}");
                previous = (eye, look);
            }
        }
    }

    #[test]
    fn malformed_and_truncated_recordings_are_rejected() {
        assert!(Recordings::parse("{}").is_err());
        let empty = r#"{"partition":{"frames":[]},"independent":{"frames":[]}}"#;
        assert!(Recordings::parse(empty).is_err());
    }
}
