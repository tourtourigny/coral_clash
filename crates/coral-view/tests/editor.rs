//! Drives the bot editor the way a player would, headless: open it, pick a bot, type new code,
//! seat it and play a match.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::text::{EditableText, TextEdit};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use coral_rules::{PLAYERS, Rules, RulesConfig};
use coral_script::{BotScript, play_game, seats_for};
use coral_view::{BotEditorPlugin, BotLibrary, CoralViewPlugin, Replay, SidePanel};

const DRIFTER: &str = include_str!("../../../bots/level1_drifter.py");

fn app() -> App {
    let rules = Rules::new(RulesConfig::default());
    let mut bots: [BotScript; PLAYERS] =
        std::array::from_fn(|s| BotScript::compile(&rules, DRIFTER, s as u64).unwrap());
    let seats = seats_for(&bots);
    let (_, turns) = play_game(&rules, &mut bots);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                    backends: None,
                    ..default()
                })),
                ..default()
            })
            .disable::<WinitPlugin>(),
    )
    .insert_resource(Replay::new(rules, seats, turns))
    .insert_resource(BotLibrary::new(
        Vec::new(),
        [
            "level1_drifter",
            "level1_drifter",
            "level1_drifter",
            "level1_drifter",
        ],
    ))
    .add_plugins((CoralViewPlugin, BotEditorPlugin));
    for _ in 0..3 {
        app.update();
    }
    app
}

fn press(app: &mut App, label: &str) {
    let world = app.world_mut();
    let mut buttons = world.query_filtered::<(Entity, &Children), With<Button>>();
    let mut texts = world.query::<&Text>();
    let target = buttons
        .iter(world)
        .find(|(_, children)| {
            children
                .iter()
                .any(|c| texts.get(world, c).is_ok_and(|t| t.0 == label))
        })
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("no button labelled {label}"));
    // Headless there is no pointer to keep the button pressed, so the press is seen by running
    // the Update schedule directly, before the UI resets it.
    *world.get_mut::<Interaction>(target).unwrap() = Interaction::Pressed;
    world.run_schedule(Update);
    if let Some(mut interaction) = app.world_mut().get_mut::<Interaction>(target) {
        *interaction = Interaction::None;
    }
    app.update();
}

fn type_code(app: &mut App, code: &str) {
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, With<EditableText>>();
    let editor = editors.single(world).unwrap();
    world
        .resource_mut::<InputFocus>()
        .set(editor, FocusCause::Pressed);
    let mut text = world.get_mut::<EditableText>(editor).unwrap();
    text.queue_edit(TextEdit::SelectAll);
    text.queue_edit(TextEdit::Insert(code.into()));
    app.update();
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
}

fn texts(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<&Text>();
    texts.iter(world).map(|t| t.0.clone()).collect()
}

#[test]
fn a_typed_bot_plays_the_next_match() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    assert_eq!(app.world().resource::<SidePanel>().width, 600.0);

    press(&mut app, "starter");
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
    assert!(texts(&mut app).iter().any(|t| t.contains("starter *")));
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
    press(&mut app, "starter");
    type_code(&mut app, "def decide(state):");
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, With<EditableText>>();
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
