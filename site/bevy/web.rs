//! The browser shell owns controls; Bevy owns the canvas, camera, and metrics.

use std::cell::{Cell, RefCell};

use bevy::ecs as bevy_ecs;
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, window::Window};
use wasm_bindgen::prelude::*;

use super::{Frame, GLIDERS, Glider, LAST_SECOND, Recordings, SLOT_SECONDS, slot};

const WEST: Color = Color::srgb(0.29, 0.82, 0.98);
const EAST: Color = Color::srgb(0.99, 0.59, 0.30);
const PLUME: Color = Color::srgb(0.58, 1.0, 0.72);
const PLANE_Y: f32 = -0.34;

#[derive(Clone, Copy, PartialEq)]
struct Controls {
    second: f32,
    independent: bool,
    camera: u8,
    yaw: f32,
    pitch: f32,
}

thread_local! {
    static INPUT: Cell<Controls> = const { Cell::new(Controls {
        second: 0.0, independent: false, camera: 0, yaw: 0.4, pitch: 0.57,
    }) };
    static LAST_SCORE: RefCell<String> = const { RefCell::new(String::new()) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

#[derive(Resource)]
struct Replay(Recordings);

#[derive(Component)]
struct GliderBody(usize);

#[derive(Component)]
struct PlumeMarker;

#[derive(Component)]
struct ReplayCamera;

#[wasm_bindgen]
pub fn mount(recording: &str) -> Result<(), JsValue> {
    let recordings = Recordings::parse(recording).map_err(|e| JsValue::from_str(&e))?;
    if STARTED.replace(true) {
        return Err(JsValue::from_str("Bevy replay is already running"));
    }
    App::new()
        .insert_resource(Replay(recordings))
        .insert_resource(ClearColor(Color::srgb(0.025, 0.085, 0.13)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some("#bevy-canvas".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (apply_replay, draw_lines, signal_ready))
        .run();
    Ok(())
}

#[wasm_bindgen]
pub fn set_controls(second: f32, independent: bool, camera: u8, yaw: f32, pitch: f32) {
    if [second, yaw, pitch].iter().all(|x| x.is_finite()) {
        INPUT.set(Controls {
            second: second.clamp(0.0, LAST_SECOND),
            independent,
            camera,
            yaw,
            pitch: pitch.clamp(0.13, 1.33),
        });
    }
}

#[wasm_bindgen]
pub fn score() -> String {
    LAST_SCORE.with_borrow(Clone::clone)
}

fn group(i: usize) -> Color {
    if i < 3 { WEST } else { EAST }
}

fn ocean(x: f32, north: f32, depth: f32) -> Vec3 {
    Vec3::new(
        (x - 5_000.0) / 1_000.0,
        -depth / 250.0,
        (north - 5_000.0) / 1_000.0,
    )
}

fn location(Glider(x, north, depth, _, _): &Glider) -> Vec3 {
    ocean(*x, *north, *depth)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.34, 0.65, 0.88),
        brightness: 500.0,
        ..default()
    });
    for (color, intensity, point) in [
        (
            Color::srgb(0.65, 0.89, 1.0),
            8_000.0,
            Vec3::new(-5.0, 10.0, 3.0),
        ),
        (
            Color::srgb(0.47, 0.82, 1.0),
            4_000.0,
            Vec3::new(3.0, 3.0, -7.0),
        ),
    ] {
        commands.spawn((
            DirectionalLight {
                color,
                illuminance: intensity,
                ..default()
            },
            Transform::from_translation(point).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }

    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 45_f32.to_radians(),
            ..default()
        }),
        Tonemapping::None,
        DistanceFog {
            color: Color::srgb(0.028, 0.14, 0.19),
            falloff: FogFalloff::Linear {
                start: 8.5,
                end: 24.0,
            },
            ..default()
        },
        Transform::from_xyz(8.0, 8.0, 12.0).looking_at(Vec3::new(0.0, -0.65, 0.0), Vec3::Y),
        ReplayCamera,
    ));

    let hull = meshes.add(Capsule3d::new(0.07, 0.30));
    let wing = meshes.add(Cuboid::new(0.59, 0.027, 0.14));
    let fin = meshes.add(Cuboid::new(0.023, 0.16, 0.11));
    let lamp = meshes.add(Sphere::new(0.039));
    for i in 0..GLIDERS {
        let c = group(i);
        let hull_mat = mats.add(StandardMaterial {
            base_color: c,
            perceptual_roughness: 0.30,
            metallic: 0.31,
            ..default()
        });
        let signal = mats.add(StandardMaterial {
            base_color: c,
            emissive: LinearRgba::from(c) * 1.5,
            unlit: true,
            ..default()
        });
        commands
            .spawn((Transform::default(), Visibility::default(), GliderBody(i)))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(hull.clone()),
                    MeshMaterial3d(hull_mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2)),
                ));
                p.spawn((
                    Mesh3d(wing.clone()),
                    MeshMaterial3d(hull_mat.clone()),
                    Transform::default(),
                ));
                p.spawn((
                    Mesh3d(fin.clone()),
                    MeshMaterial3d(hull_mat),
                    Transform::from_xyz(0.0, 0.06, 0.17),
                ));
                p.spawn((
                    Mesh3d(lamp.clone()),
                    MeshMaterial3d(signal),
                    Transform::from_xyz(0.0, 0.042, -0.18),
                ));
            });
    }

    let shell = meshes.add(Circle::new(1.0));
    commands
        .spawn((Transform::default(), Visibility::default(), PlumeMarker))
        .with_children(|p| {
            // Translucent nested discs are a marker, not a modeled concentration field.
            for (radius, alpha, offset) in
                [(0.82, 0.105, 0.0), (0.48, 0.15, 0.006), (0.23, 0.26, 0.012)]
            {
                let mat = mats.add(StandardMaterial {
                    base_color: PLUME.with_alpha(alpha),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    cull_mode: None,
                    ..default()
                });
                p.spawn((
                    Mesh3d(shell.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, offset, 0.0)
                        .with_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(radius)),
                ));
            }
        });
}

fn guided(second: f32) -> (Vec3, Vec3) {
    let shots = [
        (0.0, Vec3::new(8.0, 8.0, 12.0), 0.0),
        (300.0, Vec3::new(7.0, 5.0, 11.0), 0.0),
        (1_170.0, Vec3::new(4.4, 3.2, 9.5), -0.6),
        (1_420.0, Vec3::new(3.8, 3.6, 9.4), 0.7),
        (2_400.0, Vec3::new(0.0, 3.1, 9.5), 0.0),
        (2_600.0, Vec3::new(-2.9, 4.1, 10.0), -0.3),
        (LAST_SECOND, Vec3::new(-8.0, 8.0, 12.0), 0.0),
    ];
    let end = shots
        .iter()
        .position(|shot| shot.0 >= second)
        .unwrap_or(shots.len() - 1)
        .max(1);
    let (ta, a, xa) = shots[end - 1];
    let (tb, b, xb) = shots[end];
    let t = (second - ta) / (tb - ta);
    let blend = t * t * (3.0 - 2.0 * t);
    (
        a.lerp(b, blend),
        Vec3::new(xa + (xb - xa) * blend, -0.65, 0.0),
    )
}

#[allow(clippy::type_complexity)]
fn apply_replay(
    replay: Res<Replay>,
    mut bodies: Query<(&GliderBody, &mut Transform), (Without<PlumeMarker>, Without<ReplayCamera>)>,
    mut plume: Query<&mut Transform, (With<PlumeMarker>, Without<ReplayCamera>)>,
    mut cam: Query<&mut Transform, With<ReplayCamera>>,
    mut previous_score: Local<Option<(bool, usize, bool)>>,
) {
    let c = INPUT.get();
    let run = replay.0.recording(c.independent);
    let idx = slot(c.second);
    let frame = &run.frames[idx];
    let next = &run.frames[(idx + 1).min(run.frames.len() - 1)];
    let mix = (c.second % SLOT_SECONDS) / SLOT_SECONDS;
    for (GliderBody(i), mut transform) in &mut bodies {
        let a = location(&frame.2[*i]);
        let b = location(&next.2[*i]);
        transform.translation = a.lerp(b, mix);
        let old = if idx > 0 && a.distance_squared(b) < 0.00001 {
            location(&run.frames[idx - 1].2[*i])
        } else {
            a
        };
        if let Some(forward) = (b - old).try_normalize() {
            transform.rotation = Transform::IDENTITY.looking_to(forward, Vec3::Y).rotation;
        }
    }
    if let Ok(mut transform) = plume.single_mut() {
        transform.translation = ocean(frame.0, frame.1, 85.0);
    }
    if let Ok(mut transform) = cam.single_mut() {
        let (from, to) = match c.camera {
            1 => (Vec3::new(0.0, 16.0, 0.02), Vec3::ZERO),
            2 => {
                let flat = c.pitch.cos() * 13.5;
                (
                    Vec3::new(c.yaw.sin() * flat, c.pitch.sin() * 13.5, c.yaw.cos() * flat),
                    Vec3::new(0.0, -0.62, 0.0),
                )
            }
            _ => guided(c.second),
        };
        *transform = Transform::from_translation(from).looking_at(to, Vec3::Y);
    }

    let returned = c.second >= 2_400.0;
    let key = (c.independent, idx, returned);
    if previous_score.as_ref() != Some(&key) {
        *previous_score = Some(key);
        record_score(frame, run.recovery_s, c);
    }
}

fn record_score(frame: &Frame, recovery: Option<u32>, c: Controls) {
    let (error, missing) = frame.west_error();
    let receptions = frame.3.iter().filter(|contact| contact.2 != 0).count();
    let phase = if !c.independent && (300.0..2_400.0).contains(&c.second) {
        "Cross-group contact cut".into()
    } else if receptions == 0 {
        "No cross-group reception this slot".into()
    } else {
        format!(
            "{receptions} successful cross-group {}",
            if receptions == 1 {
                "reception"
            } else {
                "receptions"
            }
        )
    };
    let recovery = if c.second < 2_400.0 {
        "—".into()
    } else {
        match recovery {
            None => "Not reached".into(),
            Some(0) => "Already there".into(),
            Some(seconds) if c.second < 2_400.0 + seconds as f32 => "Waiting".into(),
            Some(seconds) => format!("{seconds} s"),
        }
    };
    LAST_SCORE.replace(format!(
        "{}|{missing}/3|{recovery}|{phase}",
        error.map_or_else(|| "—".into(), |m| format!("{:.2} km", m / 1_000.0)),
    ));
}

fn draw_lines(replay: Res<Replay>, mut gizmos: Gizmos) {
    let c = INPUT.get();
    let run = replay.0.recording(c.independent);
    let idx = slot(c.second);
    let frame = &run.frames[idx];
    let floor = -1.68;
    for x in -5_i8..=5 {
        let p = f32::from(x);
        let color = Color::srgba(0.26, 0.60, 0.69, if x % 5 == 0 { 0.39 } else { 0.15 });
        gizmos.line(Vec3::new(p, floor, -5.0), Vec3::new(p, floor, 5.0), color);
        gizmos.line(Vec3::new(-5.0, floor, p), Vec3::new(5.0, floor, p), color);
    }
    let rim = [
        Vec3::new(-5.0, 0.0, -5.0),
        Vec3::new(5.0, 0.0, -5.0),
        Vec3::new(5.0, 0.0, 5.0),
        Vec3::new(-5.0, 0.0, 5.0),
    ];
    let rim_color = Color::srgba(0.45, 0.75, 0.80, 0.35);
    gizmos.linestrip(rim.into_iter().chain([rim[0]]), rim_color);
    for p in rim {
        gizmos.line(p, p.with_y(floor), rim_color);
    }

    let center = ocean(frame.0, frame.1, 85.0);
    gizmos.circle(
        Isometry3d::new(center, Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2)),
        0.29,
        PLUME,
    );
    for (i, vehicle) in frame.2.iter().enumerate() {
        let color = group(i);
        gizmos.linestrip(
            run.frames[idx.saturating_sub(30)..=idx]
                .iter()
                .step_by(2)
                .map(|f| location(&f.2[i])),
            color.with_alpha(0.52),
        );
        if let (Some(x), Some(z)) = (vehicle.3, vehicle.4) {
            let estimate = ocean(x, z, 85.0).with_y(PLANE_Y);
            gizmos.line(location(vehicle), estimate, color.with_alpha(0.43));
            gizmos.circle(
                Isometry3d::new(
                    estimate,
                    Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2),
                ),
                0.11,
                color,
            );
        }
    }

    for contact in frame.3.iter().filter(|contact| contact.2 != 0) {
        let a = location(&frame.2[contact.0]);
        let b = location(&frame.2[contact.1]);
        let curve = |u: f32| a.lerp(b, u) + Vec3::Y * (0.25 * (core::f32::consts::PI * u).sin());
        let color = if contact.3 > 0 { PLUME } else { WEST };
        gizmos.linestrip(
            (0_u8..=18).map(|i| curve(f32::from(i) / 18.0)),
            color.with_alpha(0.64),
        );
        let pulse = curve((c.second % SLOT_SECONDS) / SLOT_SECONDS);
        gizmos.sphere(Isometry3d::from_translation(pulse), 0.052, color);
    }
}

fn signal_ready(mut signaled: Local<bool>) {
    if !*signaled
        && let Some(doc) = web_sys::window().and_then(|w| w.document())
        && let Some(canvas) = doc.get_element_by_id("bevy-canvas")
    {
        *signaled = canvas.set_attribute("data-bevy-ready", "true").is_ok();
    }
}
