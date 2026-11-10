//! The web version: the same reef and bot editor in a page's `#bevy-canvas`, with the built-in
//! bots instead of files and the team storage reached from the browser.

use bevy::prelude::*;
use coral_rules::{PLAYERS, PlayerId, Rules, RulesConfig};
use coral_script::{BotScript, play_game, seats_for};
use coral_view::{BotEditorPlugin, BotLibrary, CoralViewPlugin, Replay, SupabasePlugin};

const SEATS: [&str; PLAYERS] = [
    "level1_drifter",
    "level2_brute",
    "basic_pearl_diver",
    "level2_brute",
];

/// The game shown when the page opens: the four seated bots on the standard reef.
fn first_game(library: &BotLibrary) -> Replay {
    let rules = Rules::new(RulesConfig::default());
    let mut bots: [BotScript; PLAYERS] = PlayerId::ALL.map(|seat| {
        let source = &library.bots[library.seats[seat.index()]].source;
        BotScript::compile(&rules, source, 1 + u64::from(seat.0)).expect("built-in bots compile")
    });
    let seats = seats_for(&bots);
    let (_, turns) = play_game(&rules, &mut bots);
    Replay::new(rules, seats, turns)
}

pub fn main() {
    let library = BotLibrary::new(Vec::new(), SEATS);
    let replay = first_game(&library);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Coral Clash".to_string(),
                canvas: Some("#bevy-canvas".to_string()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(replay)
        .insert_resource(library)
        .add_plugins((CoralViewPlugin, BotEditorPlugin, SupabasePlugin::default()))
        .run();
}
