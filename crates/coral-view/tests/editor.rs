//! Drives the bot editor the way a player would, headless: open it, pick a bot, type new code,
//! seat it and play a match.

mod common;

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};
use common::{app, press, texts, type_code};
use coral_view::{Replay, SidePanel, TeamField};

#[test]
fn a_typed_bot_plays_the_next_match() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    assert_eq!(app.world().resource::<SidePanel>().width, 600.0);

    press(&mut app, "basic_pearl_diver");
    type_code(
        &mut app,
        "import random\nNAME = \"Typed Bot\"\nCOLOR = \"#ffffff\"\n\ndef decide(state):\n    return random.choice(legal_moves(state))\n",
    );
    press(&mut app, "E");
    press(&mut app, "Play match");
    app.update();

    let replay = app.world().resource::<Replay>();
    let names: Vec<&str> = replay.seats.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names[1], "Typed Bot");
    assert_eq!(
        names.iter().filter(|n| n.starts_with("Drifter")).count(),
        3,
        "{names:?}"
    );
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t.contains("basic_pearl_diver *"))
    );
}

#[test]
fn a_broken_bot_reports_its_error_and_keeps_the_last_game() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "level1_drifter");
    type_code(&mut app, "def decide(state)\n    return PASS\n");
    press(&mut app, "N");
    let before = app.world().resource::<Replay>().id;
    press(&mut app, "Play match");
    app.update();

    assert_eq!(app.world().resource::<Replay>().id, before);
    let shown = texts(&mut app);
    assert!(
        shown
            .iter()
            .any(|t| t.starts_with("level1_drifter (seat N)")),
        "{shown:?}"
    );
}

#[test]
fn new_lines_keep_python_indentation() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "basic_pearl_diver");
    type_code(&mut app, "def decide(state):");
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, (With<EditableText>, Without<TeamField>)>();
    let editor = editors.single(world).unwrap();
    world
        .resource_mut::<InputFocus>()
        .set(editor, FocusCause::Pressed);
    world
        .get_mut::<EditableText>(editor)
        .unwrap()
        .queue_edit(TextEdit::Insert("\n".into()));
    app.update();
    let world = app.world_mut();
    let text = world
        .get::<EditableText>(editor)
        .unwrap()
        .editor()
        .raw_text()
        .to_string();
    assert_eq!(text, "def decide(state):\n    ");
}
