use std::f32::consts::FRAC_PI_2;

use bevy::camera::SubCameraView;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use crate::replay::{SidePanel, ViewInput};

const FOG_START: f32 = 14.0;
const FOG_END: f32 = 34.0;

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
                start: FOG_START,
                end: FOG_END,
            },
            ..default()
        },
        orbit.transform(),
        orbit,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn orbit_camera(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    input: Res<ViewInput>,
    panel: Res<SidePanel>,
    mut cameras: Query<(
        &mut OrbitCamera,
        &mut Transform,
        &mut Camera,
        &mut DistanceFog,
    )>,
) {
    for (mut orbit, mut transform, mut camera, mut fog) in &mut cameras {
        if input.keyboard {
            if keys.just_pressed(KeyCode::KeyT) {
                *orbit = OrbitCamera::TOP_DOWN;
            }
            if keys.just_pressed(KeyCode::KeyV) {
                *orbit = OrbitCamera::DEFAULT;
            }
        }
        if input.pointer {
            if buttons.pressed(MouseButton::Left) || buttons.pressed(MouseButton::Right) {
                orbit.yaw -= motion.delta.x * 0.006;
                orbit.pitch = (orbit.pitch + motion.delta.y * 0.006).clamp(0.2, FRAC_PI_2 - 0.001);
            }
            let lines = match scroll.unit {
                MouseScrollUnit::Line => scroll.delta.y,
                MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
            };
            orbit.distance = (orbit.distance * (1.0 - lines * 0.1)).clamp(6.0, 40.0);
        }

        // With a side panel open, the reef is centred in the space left of it and moved back
        // so it still fits.
        let target = camera
            .physical_target_size()
            .zip(camera.target_scaling_factor());
        let (sub_view, zoom) = match target {
            Some((size, scale)) if panel.width > 0.0 && size.x as f32 > panel.width * scale => {
                let covered = (panel.width * scale).round() as u32;
                let view = SubCameraView {
                    full_size: UVec2::new(size.x + covered, size.y),
                    offset: Vec2::new(covered as f32, 0.0),
                    size,
                };
                (
                    Some(view),
                    (size.x as f32 / (size.x - covered) as f32).sqrt(),
                )
            }
            _ => (None, 1.0),
        };
        let falloff = FogFalloff::Linear {
            start: FOG_START * zoom,
            end: FOG_END * zoom,
        };
        if !matches!(fog.falloff, FogFalloff::Linear { start, .. } if start == FOG_START * zoom) {
            fog.falloff = falloff;
        }
        if camera.sub_camera_view != sub_view {
            camera.sub_camera_view = sub_view;
        }
        *transform = OrbitCamera {
            distance: orbit.distance * zoom,
            ..*orbit
        }
        .transform();
    }
}
