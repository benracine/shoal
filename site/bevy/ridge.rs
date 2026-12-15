//! Playback of the ridge study. All science and network events come from Rust's recording.

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Recording {
    version: u8,
    ridge: [[f32; 2]; 3],
    duration_s: usize,
    issue_ms: u32,
    study: Run,
    control: Run,
}

#[derive(Deserialize)]
struct Run {
    positions: Vec<[[f32; 2]; 4]>,
    plume_east_m: Vec<f32>,
    events: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    ms: u32,
    #[serde(flatten)]
    event: Event,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Event {
    Sample { glider: usize, sample: Observation },
    Send {},
    Shadow { sender: usize, receiver: usize },
    Receive { sender: usize, receiver: usize },
    Applied { glider: usize, command: Command },
    ShoreReport { via: usize, report: Report },
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct Observation {
    source_ms: u32,
    milli_level: u16,
}

#[derive(Clone, Copy, Deserialize)]
struct Command {
    interval_s: u16,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct Report {
    origin: usize,
    status: Status,
    sample: Observation,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct Status {
    source_ms: u32,
    applied_id: Option<u16>,
}

#[derive(Serialize)]
struct View {
    cadence_s: [u16; 3],
    observations: [Option<Observation>; 3],
    shore: [Option<Shore>; 3],
}

#[derive(Clone, Copy, Serialize)]
struct Shore {
    via: usize,
    received_ms: u32,
    report: Report,
}

impl Recording {
    fn parse(json: &str) -> Result<Self, String> {
        let data: Self = serde_json::from_str(json).map_err(|error| error.to_string())?;
        if data.version != 1
            || !data.ridge.windows(2).all(|pair| pair[0][0] < pair[1][0])
            || data.duration_s > 3_600
            || data.issue_ms as usize > data.duration_s * 1_000
            || ![&data.study, &data.control].into_iter().all(|run| {
                run.positions.len() == data.duration_s + 1
                    && run.plume_east_m.len() == data.duration_s + 1
                    && run.events.windows(2).all(|pair| pair[0].ms <= pair[1].ms)
                    && run.events.iter().all(|entry| {
                        entry.ms as usize <= data.duration_s * 1_000 && entry.event.valid()
                    })
            })
        {
            return Err("Ridge recording has invalid geometry, event order, or version".into());
        }
        Ok(data)
    }

    #[cfg(target_arch = "wasm32")]
    fn run(&self, control: bool) -> &Run {
        if control { &self.control } else { &self.study }
    }
}

impl Event {
    fn valid(&self) -> bool {
        match *self {
            Self::Sample { glider, .. } | Self::Applied { glider, .. } => (1..4).contains(&glider),
            Self::ShoreReport { via, report } => {
                (1..4).contains(&via) && (1..4).contains(&report.origin)
            }
            Self::Receive { sender, receiver } | Self::Shadow { sender, receiver } => {
                sender < 4 && receiver < 4 && sender != receiver
            }
            Self::Send {} => true,
        }
    }
}

impl Run {
    fn state(&self, ms: u32) -> View {
        let mut view = View {
            cadence_s: [60; 3],
            observations: [None; 3],
            shore: [None; 3],
        };
        for entry in self.events.iter().take_while(|entry| entry.ms <= ms) {
            match entry.event {
                Event::Applied { glider, command } => {
                    view.cadence_s[glider - 1] = command.interval_s
                }
                Event::Sample { glider, sample } => view.observations[glider - 1] = Some(sample),
                Event::ShoreReport { via, report } => {
                    view.shore[report.origin - 1] = Some(Shore {
                        via,
                        report,
                        received_ms: entry.ms,
                    });
                }
                _ => {}
            }
        }
        view
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{Event, Recording};
    use bevy::ecs as bevy_ecs;
    use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, window::Window};
    use std::cell::{Cell, RefCell};
    use wasm_bindgen::prelude::*;

    #[derive(Resource)]
    struct Replay(Recording);
    #[derive(Component)]
    struct Body(usize);
    #[derive(Component)]
    struct Patch;
    #[derive(Component)]
    struct Slope(usize);
    #[derive(Component)]
    struct RidgeCamera;

    thread_local! {
        static INPUT: Cell<(u32, bool)> = const { Cell::new((0, false)) };
        static DATA: RefCell<String> = const { RefCell::new(String::new()) };
        static STARTED: Cell<bool> = const { Cell::new(false) };
    }

    #[wasm_bindgen]
    pub fn mount_ridge(json: &str) -> Result<(), JsValue> {
        let recording = Recording::parse(json).map_err(|e| JsValue::from_str(&e))?;
        if STARTED.replace(true) {
            return Err(JsValue::from_str("Ridge playback is already running"));
        }
        App::new()
            .insert_resource(Replay(recording))
            .insert_resource(ClearColor(Color::srgb(0.018, 0.075, 0.11)))
            .add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#ridge-canvas".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    ..default()
                }),
                ..default()
            }))
            .add_systems(Startup, setup)
            .add_systems(Update, (update, contacts))
            .run();
        Ok(())
    }

    #[wasm_bindgen]
    pub fn set_ridge_time(ms: u32, control: bool) {
        INPUT.set((ms, control));
    }

    #[wasm_bindgen]
    pub fn ridge_state() -> String {
        DATA.with_borrow(Clone::clone)
    }

    fn point([east, depth]: [f32; 2]) -> Vec3 {
        Vec3::new((east - 515.0) / 100.0, -depth / 100.0, 0.0)
    }

    fn setup(
        mut commands: Commands,
        replay: Res<Replay>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut mats: ResMut<Assets<StandardMaterial>>,
    ) {
        commands.insert_resource(AmbientLight {
            color: Color::srgb(0.60, 0.76, 0.90),
            brightness: 460.0,
            ..default()
        });
        commands.spawn((
            DirectionalLight {
                illuminance: 3_500.0,
                ..default()
            },
            Transform::from_xyz(-4.0, 6.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        commands.spawn((
            Camera3d::default(),
            // The small WebGL build does not ship tonemapping lookup textures.
            Tonemapping::None,
            RidgeCamera,
            Transform::from_xyz(0.0, 2.2, 12.5).looking_at(Vec3::new(0.0, -1.2, 0.0), Vec3::Y),
        ));
        let bottom = mats.add(Color::srgb(0.09, 0.23, 0.25));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(13.0, 0.12, 4.0))),
            MeshMaterial3d(bottom.clone()),
            Transform::from_xyz(0.0, -3.06, 0.0),
        ));
        for i in 0..2 {
            commands.spawn((
                Slope(i),
                Mesh3d(meshes.add(Cuboid::new(1.0, 0.09, 3.35))),
                MeshMaterial3d(bottom.clone()),
                Transform::default(),
            ));
        }
        let [west, crest, east] = replay.0.ridge.map(point);
        commands.spawn((
            Slope(2),
            Mesh3d(meshes.add(Triangle3d::new(west, east, crest))),
            MeshMaterial3d(bottom),
            Transform::from_xyz(0.0, 0.0, 1.67),
        ));
        for (id, color) in [
            Color::srgb(0.94, 0.95, 1.0),
            Color::srgb(0.32, 0.82, 1.0),
            Color::srgb(1.0, 0.66, 0.28),
            Color::srgb(1.0, 0.47, 0.26),
        ]
        .into_iter()
        .enumerate()
        {
            let mut shape = Transform::default();
            shape.scale = if id == 0 {
                Vec3::new(1.0, 1.0, 1.0)
            } else {
                Vec3::new(1.8, 0.68, 0.65)
            };
            commands.spawn((
                Body(id),
                Mesh3d(meshes.add(Sphere::new(0.125))),
                MeshMaterial3d(mats.add(color)),
                shape,
            ));
        }
        commands.spawn((
            Patch,
            Mesh3d(meshes.add(Sphere::new(1.0))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::srgba(0.31, 0.96, 0.66, 0.20),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::from_scale(Vec3::new(0.48, 0.17, 0.51)),
        ));
    }

    fn update(
        replay: Res<Replay>,
        mut bodies: Query<
            (&Body, &mut Transform),
            (Without<Patch>, Without<Slope>, Without<RidgeCamera>),
        >,
        mut patch: Query<&mut Transform, (With<Patch>, Without<Slope>, Without<RidgeCamera>)>,
        mut slopes: Query<(&Slope, &mut Transform, &mut Visibility), Without<RidgeCamera>>,
        mut camera: Query<&mut Transform, With<RidgeCamera>>,
        mut previous: Local<Option<(u32, bool)>>,
    ) {
        let (ms, control) = INPUT.get();
        if *previous == Some((ms, control)) {
            return;
        }
        *previous = Some((ms, control));
        let recording = &replay.0;
        let run = recording.run(control);
        let t = (ms as usize / 1_000).min(recording.duration_s);
        let next = (t + 1).min(recording.duration_s);
        let blend = (ms % 1_000) as f32 / 1_000.0;
        for (body, mut transform) in &mut bodies {
            transform.translation =
                point(run.positions[t][body.0]).lerp(point(run.positions[next][body.0]), blend);
        }
        for mut transform in &mut patch {
            transform.translation = point([run.plume_east_m[t], 135.0]);
        }
        for (slope, mut transform, mut visible) in &mut slopes {
            *visible = if control {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
            if slope.0 == 2 {
                continue;
            }
            let a = point(recording.ridge[slope.0]);
            let b = point(recording.ridge[slope.0 + 1]);
            let d = b - a;
            transform.translation = (a + b) * 0.5;
            transform.rotation = Quat::from_rotation_z(d.y.atan2(d.x));
            transform.scale.x = d.length();
        }
        for mut transform in &mut camera {
            let progress = t as f32 / recording.duration_s.max(1) as f32;
            let target = Vec3::new(progress * 1.6 - 0.55, -1.33, 0.0);
            *transform = Transform::from_xyz(progress * 2.8 - 1.2, 1.4, 12.1 - 2.4 * progress)
                .looking_at(target, Vec3::Y);
        }
        if let Ok(value) = serde_json::to_string(&(ms, control, run.state(ms))) {
            DATA.replace(value);
        }
    }

    fn contacts(replay: Res<Replay>, mut draw: Gizmos) {
        let (ms, control) = INPUT.get();
        let run = replay.0.run(control);
        let sec = (ms as usize / 1_000).min(replay.0.duration_s);
        let bounds = ms.saturating_sub(5_000);
        let start = run.events.partition_point(|entry| entry.ms < bounds);
        for entry in run.events[start..]
            .iter()
            .take_while(|entry| entry.ms <= ms)
        {
            let (sender, receiver, color) = match entry.event {
                Event::Receive { sender, receiver } => {
                    (sender, receiver, Color::srgb(0.42, 1.0, 0.72))
                }
                Event::Shadow { sender, receiver } => {
                    (sender, receiver, Color::srgb(1.0, 0.35, 0.31))
                }
                _ => continue,
            };
            draw.line(
                point(run.positions[sec][sender]),
                point(run.positions[sec][receiver]),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Recording, Run};

    #[test]
    fn playback_does_not_show_confirmation_early() {
        let run: Run = serde_json::from_str(r#"{
            "positions":[[[0,0],[0,0],[0,0],[0,0]]], "plume_east_m":[0],
            "events":[
            {"ms":10,"kind":"applied","glider":3,"command":{"interval_s":30}},
            {"ms":40,"kind":"shore_report","via":1,"report":{"origin":3,"status":{"source_ms":27,"applied_id":1},"sample":{"source_ms":20,"milli_level":12}}}
            ]}"#).unwrap();
        assert_eq!(run.state(9).cadence_s, [60, 60, 60]);
        assert_eq!(run.state(10).cadence_s, [60, 60, 30]);
        assert!(run.state(39).shore[2].is_none());
        let report = run.state(40).shore[2].unwrap();
        assert_eq!(
            (
                report.received_ms,
                report.report.status.source_ms,
                report.via
            ),
            (40, 27, 1)
        );
    }

    #[test]
    fn invalid_schema_is_not_played() {
        assert!(Recording::parse("{}").is_err());
    }
}
