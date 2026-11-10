use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use coral_rules::{Board, Cell, Move, PLAYERS, PlayerId};

use crate::replay::Replay;

/// Height of the reef bed's top surface.
const REEF_TOP: f32 = 0.0;
const SEABED: f32 = -0.6;
const GROW_SECONDS: f32 = 0.45;

/// World position of the centre of a reef cell, on the reef surface.
pub fn cell_position(board: &Board, cell: Cell) -> Vec3 {
    let centre = (f32::from(board.width) - 1.0) / 2.0;
    Vec3::new(
        f32::from(cell.x) - centre,
        REEF_TOP,
        f32::from(cell.y) - centre,
    )
}

/// A cheap, stable pseudo-random number in [0, 1) for decoration and per-cell variety.
fn hash01(a: i32, b: i32, salt: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h ^= (salt as u32).wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h % 10_000) as f32 / 10_000.0
}

pub fn color_of(rgb: [u8; 3]) -> Color {
    Color::srgb_u8(rgb[0], rgb[1], rgb[2])
}

/// Materials for each seat's coral: the body, the polyps on top, and the glow of the last move.
#[derive(Resource)]
pub struct CoralMaterials {
    body: [Handle<StandardMaterial>; PLAYERS],
    polyp: [Handle<StandardMaterial>; PLAYERS],
    glow: [Handle<StandardMaterial>; PLAYERS],
    body_mesh: Handle<Mesh>,
    polyp_mesh: Handle<Mesh>,
}

/// One cell of coral on the reef.
#[derive(Component)]
pub struct CoralCell {
    slot: usize,
    owner: PlayerId,
    born: f32,
    body: Entity,
}

/// The coral entities on the reef, by board slot.
#[derive(Resource, Default)]
pub struct CoralMap {
    cells: HashMap<usize, Entity>,
    /// The [`Replay::id`] the coral was grown for.
    replay: Option<u64>,
}

#[derive(Component)]
pub struct StartShell(PlayerId);

/// The four colours of a seat's coral: body, polyps, last-move glow and start shell.
fn seat_materials(rgb: [u8; 3]) -> [StandardMaterial; 4] {
    let base = color_of(rgb);
    // A little self-glow keeps each bot's colour true under the blue water light.
    let coral = |light: f32, glow: f32| StandardMaterial {
        base_color: base.mix(&Color::WHITE, light),
        emissive: base.to_linear() * glow,
        perceptual_roughness: 0.55,
        ..default()
    };
    [
        coral(0.0, 0.35),
        coral(0.2, 0.45),
        coral(0.15, 1.2),
        StandardMaterial {
            base_color: base,
            emissive: base.to_linear() * 0.4,
            ..default()
        },
    ]
}

/// A pearl on the reef. It rests on the tile, then sits on top of the coral that covers it.
#[derive(Component)]
pub struct Pearl(Cell);

#[derive(Component)]
pub struct Seaweed {
    phase: f32,
}

#[derive(Component)]
pub struct Bubble {
    speed: f32,
    start: Vec3,
}

pub fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    replay: Res<Replay>,
) {
    let board = &replay.rules.board;
    let radius = f32::from(board.width) / 2.0;

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.7, 0.9, 1.0),
            illuminance: 6_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-5.0, 14.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Sandy seabed, and the reef bed raised on it.
    let sand = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(122, 140, 128),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 120.0))),
        MeshMaterial3d(sand),
        Transform::from_xyz(0.0, SEABED, 0.0),
    ));
    let bed = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(58, 84, 88),
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(radius + 0.45, 0.5))),
        MeshMaterial3d(bed),
        Transform::from_xyz(0.0, REEF_TOP - 0.36, 0.0),
    ));

    let tile = meshes.add(Cuboid::new(0.95, 0.2, 0.95));
    for cell in board.cells() {
        let shade = 0.85 + 0.25 * hash01(cell.x.into(), cell.y.into(), 1);
        let material = materials.add(StandardMaterial {
            base_color: Color::srgb(0.30 * shade, 0.45 * shade, 0.46 * shade),
            perceptual_roughness: 0.85,
            ..default()
        });
        commands.spawn((
            Mesh3d(tile.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(cell_position(board, cell) - Vec3::Y * 0.1),
        ));
    }

    // Rocks: boulders that fill their cell of the reef bed.
    let boulder = meshes.add(Sphere::new(1.0));
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(92, 88, 80),
        perceptual_roughness: 1.0,
        ..default()
    });
    for &rock in &board.rocks {
        let at = cell_position(board, rock);
        let lean = hash01(rock.x.into(), rock.y.into(), 50);
        commands.spawn((
            Mesh3d(tile.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(at - Vec3::Y * 0.1),
        ));
        commands.spawn((
            Mesh3d(boulder.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(at + Vec3::Y * 0.12)
                .with_rotation(Quat::from_rotation_y(lean * 3.0))
                .with_scale(Vec3::new(0.5, 0.42 + 0.1 * lean, 0.45)),
        ));
    }

    // Pearls: glowing white, so they read from any angle.
    let pearl_mesh = meshes.add(Sphere::new(0.17));
    let nacre = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.95, 1.0),
        emissive: LinearRgba::rgb(0.5, 0.5, 0.6),
        metallic: 0.3,
        perceptual_roughness: 0.15,
        ..default()
    });
    for &pearl in &board.pearls {
        commands.spawn((
            Mesh3d(pearl_mesh.clone()),
            MeshMaterial3d(nacre.clone()),
            Transform::from_translation(cell_position(board, pearl) + Vec3::Y * 0.17),
            Pearl(pearl),
        ));
    }

    // A shell marks each start cell until its owner covers it.
    let shell = meshes.add(Torus {
        minor_radius: 0.06,
        major_radius: 0.28,
    });
    for seat in PlayerId::ALL {
        let [.., shell_material] = seat_materials(replay.seats[seat.index()].color);
        let material = materials.add(shell_material);
        let at = cell_position(board, board.start_cells[seat.index()]);
        commands.spawn((
            Mesh3d(shell.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(at + Vec3::Y * 0.05),
            StartShell(seat),
        ));
    }

    spawn_decor(&mut commands, &mut meshes, &mut materials, radius);

    let all = replay.seats.clone().map(|s| seat_materials(s.color));
    commands.insert_resource(CoralMaterials {
        body: all.clone().map(|[body, ..]| materials.add(body)),
        polyp: all.clone().map(|[_, polyp, ..]| materials.add(polyp)),
        glow: all.map(|[_, _, glow, _]| materials.add(glow)),
        body_mesh: meshes.add(Cuboid::new(0.84, 0.3, 0.84)),
        polyp_mesh: meshes.add(Sphere::new(1.0)),
    });
}

fn spawn_decor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    radius: f32,
) {
    let weed = meshes.add(Capsule3d::new(0.07, 1.0));
    let greens = [
        Color::srgb_u8(46, 139, 87),
        Color::srgb_u8(34, 112, 70),
        Color::srgb_u8(85, 160, 70),
    ]
    .map(|c| {
        materials.add(StandardMaterial {
            base_color: c,
            perceptual_roughness: 0.7,
            ..default()
        })
    });
    for i in 0..26 {
        let angle = i as f32 / 26.0 * std::f32::consts::TAU + hash01(i, 3, 2) * 0.3;
        let distance = radius + 1.4 + hash01(i, 5, 3) * 3.5;
        let base = Vec3::new(angle.cos() * distance, SEABED, angle.sin() * distance);
        for blade in 0..3 {
            let height = 1.2 + hash01(i, blade, 4) * 1.6;
            let offset = Vec3::new(
                hash01(i, blade, 5) * 0.5 - 0.25,
                height / 2.0,
                hash01(i, blade, 6) * 0.5 - 0.25,
            );
            // The blade sways around its root: the mesh hangs above a pivot on the seabed.
            commands
                .spawn((
                    Transform::from_translation(base + offset.with_y(0.0)),
                    Visibility::default(),
                    Seaweed {
                        phase: hash01(i, blade, 7) * 6.0,
                    },
                ))
                .with_child((
                    Mesh3d(weed.clone()),
                    MeshMaterial3d(greens[(i as usize + blade as usize) % 3].clone()),
                    Transform::from_xyz(0.0, height / 2.0, 0.0)
                        .with_scale(Vec3::new(1.0, height, 1.0)),
                ));
        }
    }

    let rock = meshes.add(Sphere::new(1.0));
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(110, 112, 104),
        perceptual_roughness: 0.95,
        ..default()
    });
    for i in 0..14 {
        let angle = i as f32 / 14.0 * std::f32::consts::TAU + 0.2;
        let distance = radius + 2.0 + hash01(i, 8, 9) * 4.0;
        let size = 0.3 + hash01(i, 9, 9) * 0.6;
        commands.spawn((
            Mesh3d(rock.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(angle.cos() * distance, SEABED, angle.sin() * distance)
                .with_scale(Vec3::new(size * 1.4, size * 0.6, size)),
        ));
    }

    let bubble = meshes.add(Sphere::new(1.0));
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.85, 0.95, 1.0, 0.35),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.1,
        ..default()
    });
    for i in 0..36 {
        let angle = hash01(i, 11, 1) * std::f32::consts::TAU;
        let distance = hash01(i, 12, 1) * (radius + 4.0);
        let start = Vec3::new(angle.cos() * distance, SEABED, angle.sin() * distance);
        let size = 0.04 + hash01(i, 13, 1) * 0.07;
        commands.spawn((
            Mesh3d(bubble.clone()),
            MeshMaterial3d(glass.clone()),
            Transform::from_translation(start + Vec3::Y * hash01(i, 14, 1) * 10.0)
                .with_scale(Vec3::splat(size)),
            NotShadowCaster,
            Bubble {
                speed: 0.6 + hash01(i, 15, 1) * 0.8,
                start,
            },
        ));
    }
}

pub fn animate_decor(
    time: Res<Time>,
    mut weeds: Query<(&Seaweed, &mut Transform), Without<Bubble>>,
    mut bubbles: Query<(&Bubble, &mut Transform), Without<Seaweed>>,
) {
    let t = time.elapsed_secs();
    for (weed, mut transform) in &mut weeds {
        let sway = (t * 0.9 + weed.phase).sin() * 0.08;
        transform.rotation = Quat::from_rotation_z(sway) * Quat::from_rotation_x(sway * 0.5);
    }
    for (bubble, mut transform) in &mut bubbles {
        transform.translation.y += bubble.speed * time.delta_secs();
        transform.translation.x = bubble.start.x + (t * 1.3 + bubble.speed * 7.0).sin() * 0.08;
        if transform.translation.y > 9.0 {
            transform.translation = bubble.start;
        }
    }
}

/// Keeps the coral on the reef in step with the replay: new cells grow in, removed ones (when
/// stepping back) disappear, and the last move glows.
#[allow(clippy::too_many_arguments)]
pub fn sync_coral(
    mut commands: Commands,
    time: Res<Time>,
    replay: Res<Replay>,
    materials: Res<CoralMaterials>,
    mut map: ResMut<CoralMap>,
    mut assets: ResMut<Assets<StandardMaterial>>,
    mut shells: Query<(
        &StartShell,
        &mut Visibility,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut pearls: Query<(&Pearl, &mut Transform), Without<CoralCell>>,
    mut cells: Query<(&CoralCell, &mut Transform)>,
    mut bodies: Query<&mut MeshMaterial3d<StandardMaterial>, Without<StartShell>>,
) {
    let board = &replay.rules.board;
    let state = replay.state();
    let now = time.elapsed_secs();

    if map.replay != Some(replay.id) {
        // A new game: clear the reef and repaint every seat in its new bot's colours.
        for (_, entity) in map.cells.drain() {
            commands.entity(entity).despawn();
        }
        if map.replay.is_some() {
            for seat in PlayerId::ALL {
                let [body, polyp, glow, shell] = seat_materials(replay.seats[seat.index()].color);
                let i = seat.index();
                for (handle, material) in [
                    (&materials.body[i], body),
                    (&materials.polyp[i], polyp),
                    (&materials.glow[i], glow),
                ] {
                    if let Some(mut slot) = assets.get_mut(handle) {
                        *slot = material;
                    }
                }
                for (owner, _, handle) in &shells {
                    if owner.0 == seat
                        && let Some(mut slot) = assets.get_mut(&handle.0)
                    {
                        *slot = shell.clone();
                    }
                }
            }
        }
        map.replay = Some(replay.id);
    }

    if replay.is_changed() {
        let wanted: HashMap<usize, PlayerId> = state
            .cells
            .iter()
            .enumerate()
            .filter_map(|(slot, owner)| owner.map(|o| (slot, o)))
            .collect();
        map.cells.retain(|slot, entity| {
            let keep = wanted.contains_key(slot);
            if !keep {
                commands.entity(*entity).despawn();
            }
            keep
        });
        for (&slot, &owner) in &wanted {
            if map.cells.contains_key(&slot) {
                continue;
            }
            let entity = spawn_coral(&mut commands, &materials, board, slot, owner, now);
            map.cells.insert(slot, entity);
        }
        for (pearl, mut transform) in &mut pearls {
            let covered = state.owner(board, pearl.0).is_some();
            let lift = if covered { 0.5 } else { 0.17 };
            transform.translation = cell_position(board, pearl.0) + Vec3::Y * lift;
        }
        for (shell, mut visibility, _) in &mut shells {
            let covered = state
                .owner(board, board.start_cells[shell.0.index()])
                .is_some();
            visibility.set_if_neq(if covered {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }

    let last: Vec<usize> = match replay.last_turn().map(|t| t.decision.mv) {
        Some(Move::Place(placement)) => replay
            .rules
            .cells_of(placement)
            .map(|cells| cells.filter_map(|c| board.index(c)).collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (coral, mut transform) in &mut cells {
        let grown = ((now - coral.born) / GROW_SECONDS).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - grown).powi(3);
        transform.scale = Vec3::new(0.6 + 0.4 * eased, eased.max(0.02), 0.6 + 0.4 * eased);
        if let Ok(mut body) = bodies.get_mut(coral.body) {
            let material = if last.contains(&coral.slot) {
                &materials.glow[coral.owner.index()]
            } else {
                &materials.body[coral.owner.index()]
            };
            if body.0 != *material {
                body.0 = material.clone();
            }
        }
    }
}

fn spawn_coral(
    commands: &mut Commands,
    materials: &CoralMaterials,
    board: &Board,
    slot: usize,
    owner: PlayerId,
    born: f32,
) -> Entity {
    let cell = board.cell_at(slot);
    let seat = owner.index();
    let body = commands
        .spawn((
            Mesh3d(materials.body_mesh.clone()),
            MeshMaterial3d(materials.body[seat].clone()),
            Transform::from_xyz(0.0, 0.15, 0.0),
        ))
        .id();
    let mut parent = commands.spawn((
        Transform::from_translation(cell_position(board, cell))
            .with_scale(Vec3::new(1.0, 0.02, 1.0)),
        Visibility::default(),
    ));
    parent.add_child(body);
    parent.with_children(|coral| {
        for i in 0..4 {
            let x = hash01(cell.x.into(), cell.y.into(), 20 + i) * 0.56 - 0.28;
            let z = hash01(cell.x.into(), cell.y.into(), 30 + i) * 0.56 - 0.28;
            let r = 0.08 + hash01(cell.x.into(), cell.y.into(), 40 + i) * 0.07;
            coral.spawn((
                Mesh3d(materials.polyp_mesh.clone()),
                MeshMaterial3d(materials.polyp[seat].clone()),
                Transform::from_xyz(x, 0.3 + r * 0.4, z).with_scale(Vec3::new(r, r * 1.3, r)),
            ));
        }
    });
    let id = parent.id();
    commands.entity(id).insert(CoralCell {
        slot,
        owner,
        born,
        body,
    });
    id
}
