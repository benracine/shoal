//! Bevy's schematic view of the two recorded modem networks, not an acoustic solver.
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::{prelude::*, window::Window};
use std::cell::Cell;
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

thread_local! {
    static PULSES: Cell<[Pulse; 2]> = Cell::default();
    static STARTED: Cell<bool> = const { Cell::new(false) };
    static DRAWING: Cell<bool> = const { Cell::new(false) };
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
        .add_systems(Update, draw_packets)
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

fn site_pos(arm: usize, node: usize) -> Vec3 {
    let offset = if arm == 0 { -2.8 } else { 2.8 };
    Vec3::from_array(NODES[node]) + Vec3::new(offset, 0.0, 0.0)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.64, 0.82, 0.98),
        brightness: 300.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 3400.0,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 0.54, ..default() }),
        Tonemapping::None,
        Transform::from_xyz(0.0, 3.5, 12.0).looking_at(Vec3::new(0.0, -0.8, 0.0), Vec3::Y),
    ));
    let seabed = materials.add(Color::srgb(0.14, 0.30, 0.34));
    let rock = materials.add(Color::srgb(0.18, 0.43, 0.44));
    let shore = materials.add(Color::srgb(0.91, 0.95, 1.0));
    let glider = materials.add(Color::srgb(0.34, 0.76, 0.87));
    let listener = materials.add(Color::srgb(1.0, 0.58, 0.24));
    let capsule = meshes.add(Sphere::new(0.18));
    for arm in 0..2 {
        let offset = site_pos(arm, 0).x - NODES[0][0];
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(5.15, 0.12, 2.7))),
            MeshMaterial3d(seabed.clone()),
            Transform::from_xyz(offset, -1.45, 0.0),
        ));
        for (dx, height, width) in [(0.55, 0.4, 0.7), (1.1, 0.9, 0.55), (1.6, 0.4, 0.63)] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(width, height, 1.75))),
                MeshMaterial3d(rock.clone()),
                Transform::from_xyz(offset + dx, -1.4 + height * 0.5, -0.25),
            ));
        }
        for node in 0..4 {
            let (material, scale) = match node {
                0 => (shore.clone(), Vec3::ONE),
                3 => (listener.clone(), Vec3::new(1.85, 0.55, 0.82)),
                _ => (glider.clone(), Vec3::new(1.85, 0.55, 0.82)),
            };
            commands.spawn((
                Mesh3d(capsule.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(site_pos(arm, node)).with_scale(scale),
            ));
        }
    }
}

fn draw_packets(mut draw: Gizmos) {
    DRAWING.set(true);
    for (arm, pulse) in PULSES.get().into_iter().enumerate() {
        let from = site_pos(arm, usize::from(pulse.sender));
        let color = match pulse.category {
            1 => Color::srgb(1.0, 0.75, 0.44),
            2 => Color::srgb(0.44, 0.97, 0.73),
            _ => Color::srgb(0.64, 0.75, 0.97),
        };
        for receiver in (0_u8..4).filter(|id| pulse.listeners & (1 << id) != 0) {
            let to = site_pos(arm, usize::from(receiver));
            let arc = |t| from.lerp(to, t) + Vec3::Y * (4.0 * t * (1.0 - t) * 0.48);
            draw.linestrip((0_u8..=12).map(|step| arc(f32::from(step) / 12.0)), color);
            draw.sphere(arc(pulse.phase), 0.075, color);
        }
    }
}
