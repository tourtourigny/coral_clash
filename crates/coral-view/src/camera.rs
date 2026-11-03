use std::f32::consts::FRAC_PI_2;

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

/// A camera looking down at the reef. Drag to orbit, scroll to zoom, `T` for straight down and
/// `V` for the default angle.
#[derive(Component, Clone, Copy, Debug)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl OrbitCamera {
    pub const DEFAULT: OrbitCamera = OrbitCamera {
        yaw: 0.0,
        pitch: 1.05,
        distance: 19.5,
    };

    pub const TOP_DOWN: OrbitCamera = OrbitCamera {
        yaw: 0.0,
        pitch: FRAC_PI_2 - 0.001,
        distance: 19.5,
    };

    pub fn transform(&self) -> Transform {
        let offset = Vec3::new(
            self.distance * self.pitch.cos() * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * self.pitch.cos() * self.yaw.cos(),
        );
        Transform::from_translation(offset).looking_at(Vec3::ZERO, Vec3::Y)
    }
}

pub fn spawn_camera(mut commands: Commands) {
    let orbit = OrbitCamera::DEFAULT;
    commands.spawn((
        Camera3d::default(),
        IsDefaultUiCamera,
        DistanceFog {
            color: Color::srgb_u8(10, 52, 92),
            falloff: FogFalloff::Linear {
                start: 14.0,
                end: 34.0,
            },
            ..default()
        },
        orbit.transform(),
        orbit,
    ));
}

pub fn orbit_camera(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut cameras: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    for (mut orbit, mut transform) in &mut cameras {
        if keys.just_pressed(KeyCode::KeyT) {
            *orbit = OrbitCamera::TOP_DOWN;
        }
        if keys.just_pressed(KeyCode::KeyV) {
            *orbit = OrbitCamera::DEFAULT;
        }
        if buttons.pressed(MouseButton::Left) || buttons.pressed(MouseButton::Right) {
            orbit.yaw -= motion.delta.x * 0.006;
            orbit.pitch = (orbit.pitch + motion.delta.y * 0.006).clamp(0.2, FRAC_PI_2 - 0.001);
        }
        let lines = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        orbit.distance = (orbit.distance * (1.0 - lines * 0.1)).clamp(6.0, 40.0);
        *transform = orbit.transform();
    }
}
