//! Bevy view of Coral Clash games: a reef under the sea, coral growing in each bot's colour, and
//! a panel per player with their name, score and the pieces they still hold.

mod camera;
mod editor;
mod hud;
mod online;
mod replay;
mod scene;

use bevy::prelude::*;

pub use camera::OrbitCamera;
pub use editor::{
    BotEditorPlugin, BotLibrary, CodeEditor, EXAMPLE_BOTS, EditorStartsOpen, LibraryBot,
    PastedText, TeamCopy, TeamField,
};
pub use online::{Online, OnlineReply, OnlineRequest, SupabasePlugin};
pub use replay::{Replay, SPEEDS, SidePanel, TournamentSummary, ViewInput, tournament_replay};

/// Shows the [`Replay`] resource, which must be inserted before the plugin runs.
#[derive(Default)]
pub struct CoralViewPlugin;

/// Fira Mono with the accents French needs; Bevy's own font only has ASCII.
const FONT: &[u8] = include_bytes!("../fonts/CoralMono-Regular.ttf");

fn use_accented_font(app: &mut App) {
    if let Some(mut fonts) = app.world_mut().get_resource_mut::<Assets<Font>>() {
        fonts
            .insert(AssetId::default(), Font::from_bytes(FONT.to_vec()))
            .expect("the default font slot is free to replace");
    }
}

impl Plugin for CoralViewPlugin {
    fn build(&self, app: &mut App) {
        use_accented_font(app);
        app.insert_resource(ClearColor(Color::srgb_u8(10, 52, 92)))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb(0.45, 0.7, 1.0),
                brightness: 700.0,
                ..default()
            })
            .init_resource::<scene::CoralMap>()
            .init_resource::<hud::HudState>()
            .init_resource::<ViewInput>()
            .init_resource::<SidePanel>()
            .add_systems(
                Startup,
                (scene::spawn_scene, camera::spawn_camera, hud::spawn_hud),
            )
            .add_systems(
                Update,
                (
                    (
                        replay::replay_controls.run_if(replay::keyboard_enabled),
                        replay::advance_replay,
                    )
                        .chain(),
                    camera::orbit_camera,
                    scene::animate_decor,
                    hud::make_room,
                    (
                        hud::toggle_final.run_if(replay::keyboard_enabled),
                        scene::sync_coral,
                        hud::update_hud,
                    )
                        .chain()
                        .after(replay::advance_replay),
                ),
            );
    }
}
