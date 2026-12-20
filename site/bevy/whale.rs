//! Bevy's schematic view of the two recorded modem networks, not an acoustic solver.
use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::mesh::PrimitiveTopology;
use bevy::{prelude::*, window::Window};
use std::cell::Cell;

use crate::whale_focus::{evidence_receiver, glide_offset};
use wasm_bindgen::prelude::*;

const NODES: [[f32; 3]; 4] = [
    [-2.15, 0.15, 0.06],
    [-1.0, -0.64, 0.20],
    [0.3, -0.55, -0.12],
    [1.95, -0.7, 0.12],
];

#[derive(Clone, Copy, Default)]
struct Pulse {
    sender: u8,
    listeners: u8,
    category: u8,
    phase: f32,
}

struct Glider(usize, usize);

// The Bevy dependency is WASM-only. Its derive macro cannot resolve
// the ECS crate from this manifest's target-specific dependency table.
impl Component for Glider {
    const STORAGE_TYPE: bevy::ecs::component::StorageType =
        bevy::ecs::component::StorageType::Table;
    type Mutability = bevy::ecs::component::Immutable;
}

thread_local! {
    static SECOND: Cell<f32> = const { Cell::new(0.0) };
    static PULSES: Cell<[Pulse; 2]> = Cell::default();
    static STARTED: Cell<bool> = const { Cell::new(false) };
    static DRAWING: Cell<bool> = const { Cell::new(false) };
    static FOCUS: Cell<(bool, bool)> = const { Cell::new((false, false)) };
}

/// Start the optional 3D schematic after the visitor chooses it.
#[wasm_bindgen]
pub fn mount_whale_watch() -> Result<(), JsValue> {
    if STARTED.replace(true) {
        return Err(JsValue::from_str("The whale scene is already running."));
    }
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.022, 0.086, 0.139)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some("#whale-canvas".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (move_gliders, draw_packets, guide_camera))
        .run();
    Ok(())
}

/// Report that the event loop reached its first packet-drawing update.
#[wasm_bindgen]
pub fn whale_frame_started() -> bool {
    DRAWING.get()
}

/// Accept only the latest recorded transmission on the selected arm.
#[wasm_bindgen]
pub fn set_whale_pulse(arm: u8, sender: u8, listeners: u8, category: u8, phase: f32) {
    if arm > 1 || sender > 3 {
        return;
    }
    let mut pulses = PULSES.get();
    pulses[usize::from(arm)] = Pulse {
        sender,
        listeners,
        category,
        phase: phase.clamp(0.0, 1.0),
    };
    PULSES.set(pulses);
}

/// Select the peer-relay close-up; disable interpolation for reduced motion.
#[wasm_bindgen]
pub fn set_whale_focus(enabled: bool, reduce_motion: bool) {
    FOCUS.set((enabled, reduce_motion));
}

/// Set the shared replay time, including fractional seconds during playback.
#[wasm_bindgen]
pub fn set_whale_time(second: f32) {
    if second.is_finite() {
        SECOND.set(second.max(0.0));
    }
}

fn overview() -> Transform {
    Transform::from_xyz(0.0, 3.5, 12.0).looking_at(Vec3::new(0.0, -0.8, 0.0), Vec3::Y)
}

fn close_up(pulse: Pulse) -> Transform {
    // An idle or blocked transmission leaves the camera on C and the ridge.
    let (a, b) = evidence_receiver(pulse.sender, pulse.listeners, pulse.category).map_or_else(
        || (site_pos(1, 3), Vec3::new(3.95, -0.56, -0.25)),
        |receiver| {
            (
                site_pos(1, usize::from(pulse.sender)),
                site_pos(1, usize::from(receiver)),
            )
        },
    );
    let center = a.midpoint(b) - Vec3::Y * 0.16;
    let distance = 3.2 + a.distance(b) * 0.87;
    (Transform::from_translation(center + Vec3::new(0.06, 0.34, 1.0) * distance))
        .looking_at(center, Vec3::Y)
}

fn guide_camera(
    time: Res<Time>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
    mut arms: Query<(&Name, &mut Visibility)>,
) {
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };
    let (close, reduced) = FOCUS.get();
    for (name, mut visibility) in &mut arms {
        if name.as_str() == "Direct-only arm" {
            let desired = if close {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            if *visibility != desired {
                *visibility = desired;
            }
        }
    }
    let target = if close {
        close_up(PULSES.get()[1])
    } else {
        overview()
    };
    if reduced {
        *camera = target;
    } else {
        let blend = 1.0 - (-8.0 * time.delta_secs()).exp();
        camera.translation = camera.translation.lerp(target.translation, blend);
        camera.rotation = camera.rotation.slerp(target.rotation, blend);
    }
}

fn site_pos(arm: usize, node: usize) -> Vec3 {
    let offset = if arm == 0 { -2.8 } else { 2.8 };
    Vec3::from_array(NODES[node])
        + Vec3::new(offset, 0.0, 0.0)
        + Vec3::from_array(glide_offset(node, SECOND.get()))
}

/// A faceted backdrop, built from an illustrative crest rather than measured terrain.
fn ridge_mesh() -> Mesh {
    let x = [0.25, 0.67, 1.08, 1.43, 1.93];
    let heights = [0.0, 0.33, 0.86, 0.37, 0.0];
    let z = [-1.27, -0.75, -0.05, 0.61, 1.14];
    let taper = [0.12, 0.8, 1.0, 0.79, 0.17];
    let point = |i: usize, j: usize| {
        [
            x[i] + taper[j] * (0.13 - 0.085 * i as f32),
            -1.38 + heights[i] * taper[j],
            z[j],
        ]
    };
    let mut triangles = Vec::with_capacity(96);
    for i in 0..4 {
        for j in 0..4 {
            let a = point(i, j);
            let b = point(i, j + 1);
            let c = point(i + 1, j);
            let d = point(i + 1, j + 1);
            triangles.extend([a, b, c, c, b, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, triangles);
    mesh.compute_flat_normals();
    mesh
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.55, 0.79, 1.0),
        brightness: 210.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 3900.0,
            ..default()
        },
        Transform::from_xyz(-4.0, 6.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.54,
            ..default()
        }),
        Tonemapping::None,
        overview(),
    ));
    let seabed = materials.add(Color::srgb(0.14, 0.30, 0.34));
    let rock = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.49, 0.49),
        perceptual_roughness: 0.92,
        ..default()
    });
    let shore = materials.add(Color::srgb(0.91, 0.95, 1.0));
    let glider = materials.add(Color::srgb(0.34, 0.76, 0.87));
    let listener = materials.add(Color::srgb(1.0, 0.58, 0.24));
    let capsule = meshes.add(Capsule3d::new(0.116, 0.43));
    let shore_marker = meshes.add(Cuboid::new(0.30, 0.30, 0.30));
    let wings = meshes.add(Cuboid::new(0.13, 0.042, 0.56));
    let crest = meshes.add(ridge_mesh());
    for arm in 0..2 {
        let offset = site_pos(arm, 0).x - NODES[0][0];
        let root = commands
            .spawn((
                Name::new(if arm == 0 {
                    "Direct-only arm"
                } else {
                    "Peer-relay arm"
                }),
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(Cuboid::new(5.15, 0.12, 2.7))),
            MeshMaterial3d(seabed.clone()),
            Transform::from_xyz(offset, -1.45, 0.0),
        ));
        commands.spawn((
            ChildOf(root),
            Mesh3d(crest.clone()),
            MeshMaterial3d(rock.clone()),
            Transform::from_xyz(offset, 0.0, 0.0),
        ));
        commands.spawn((
            ChildOf(root),
            Mesh3d(shore_marker.clone()),
            MeshMaterial3d(shore.clone()),
            Transform::from_translation(site_pos(arm, 0))
                .with_rotation(Quat::from_rotation_z(core::f32::consts::FRAC_PI_4)),
        ));
        for node in 1..4 {
            let material = if node == 3 { &listener } else { &glider };
            let vehicle = commands
                .spawn((
                    ChildOf(root),
                    Glider(arm, node),
                    Transform::from_translation(site_pos(arm, node)),
                    Visibility::Inherited,
                ))
                .id();
            commands.spawn((
                ChildOf(vehicle),
                Mesh3d(capsule.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_rotation(Quat::from_rotation_z(core::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                ChildOf(vehicle),
                Mesh3d(wings.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_rotation(Quat::from_rotation_y(-0.28)),
            ));
        }
    }
}

fn move_gliders(mut gliders: Query<(&Glider, &mut Transform)>) {
    let (_, reduced) = FOCUS.get();
    for (Glider(arm, node), mut transform) in &mut gliders {
        let from = site_pos(*arm, *node);
        transform.translation = from;
        if !reduced {
            let advance = Vec3::from_array(glide_offset(*node, SECOND.get() + 1.0))
                - Vec3::from_array(glide_offset(*node, SECOND.get()));
            // The vehicle mesh points along local +X.
            transform.rotation = Quat::from_rotation_arc(Vec3::X, advance.normalize_or_zero());
        }
    }
}

fn draw_packets(mut draw: Gizmos) {
    DRAWING.set(true);
    let (close, reduced) = FOCUS.get();
    for (arm, pulse) in PULSES.get().into_iter().enumerate() {
        if close && arm == 0 {
            continue;
        }
        let from = site_pos(arm, usize::from(pulse.sender));
        let color = match pulse.category {
            1 => Color::srgb(1.0, 0.75, 0.44),
            2 => Color::srgb(0.44, 0.97, 0.73),
            _ => Color::srgb(0.64, 0.75, 0.97),
        };
        for receiver in
            (0_u8..4).filter(|id| *id != pulse.sender && pulse.listeners & (1 << id) != 0)
        {
            let to = site_pos(arm, usize::from(receiver));
            let arc = |t| from.lerp(to, t) + Vec3::Y * (4.0 * t * (1.0 - t) * 0.48);
            draw.linestrip((0_u8..=12).map(|step| arc(f32::from(step) / 12.0)), color);
            draw.sphere(arc(if reduced { 0.5 } else { pulse.phase }), 0.075, color);
            draw.sphere(to, 0.19, color);
        }
    }
}
