//! Drives the bot editor the way a player would, headless: open it, pick a bot, type new code,
//! seat it and play a match.

mod common;

use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit, TextReadWriteMode};
use bevy::window::{
    CursorMoved, PrimaryWindow, WindowCreated, WindowEvent, WindowResized, WindowResolution,
};
use common::{app, press, texts, type_code};
use coral_script::TurnTime;
use coral_view::{Replay, SidePanel, TeamField, ViewInput};

#[test]
fn a_typed_bot_plays_the_next_match() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    assert_eq!(app.world().resource::<SidePanel>().width, 600.0);

    press(&mut app, "pearl_diver");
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
    assert!(texts(&mut app).iter().any(|t| t.contains("pearl_diver *")));
}

#[test]
fn a_broken_bot_reports_its_error_and_keeps_the_last_game() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "drifter");
    type_code(&mut app, "def decide(state)\n    return PASS\n");
    press(&mut app, "N");
    let before = app.world().resource::<Replay>().id;
    press(&mut app, "Play match");
    app.update();

    assert_eq!(app.world().resource::<Replay>().id, before);
    let shown = texts(&mut app);
    assert!(
        shown.iter().any(|t| t.starts_with("drifter (player N)")),
        "{shown:?}"
    );
}

#[test]
fn new_lines_keep_python_indentation() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "pearl_diver");
    type_code(&mut app, "def decide(state):");
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, With<coral_view::CodeEditor>>();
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

#[test]
fn new_bots_start_from_the_template_and_clones_copy_the_edits() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "New bot");
    assert!(common::has_button(&mut app, "my_bot"));
    assert!(common::editor_text(&mut app).contains("def decide"));

    press(&mut app, "brute");
    type_code(&mut app, "edited brute");
    press(&mut app, "Clone");
    assert!(common::has_button(&mut app, "brute_copy"));
    assert_eq!(common::editor_text(&mut app), "edited brute");
    press(&mut app, "Clone");
    assert!(common::has_button(&mut app, "brute_copy_copy"));
}

#[test]
fn bots_are_renamed_from_the_bot_name_box() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "New bot");
    common::type_field(&mut app, TeamField::BotName, "coral queen");
    press(&mut app, "Rename");
    assert!(common::has_button(&mut app, "coral queen"));
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "Editing coral queen.py")
    );

    common::type_field(&mut app, TeamField::BotName, "drifter");
    press(&mut app, "Rename");
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "A bot is already called drifter.")
    );

    press(&mut app, "brute");
    let world = app.world_mut();
    let mut fields = world.query::<(&EditableText, &TeamField)>();
    let shown = fields
        .iter(world)
        .find(|(_, f)| **f == TeamField::BotName)
        .map(|(t, _)| t.editor().raw_text().to_string());
    assert_eq!(shown.as_deref(), Some("brute"));
}

#[test]
fn every_text_box_has_a_visible_cursor_and_replays_start_at_normal_speed() {
    let mut app = app();
    let world = app.world_mut();
    let mut boxes = world.query::<(&EditableText, Option<&bevy::text::TextCursorStyle>)>();
    let styles: Vec<_> = boxes.iter(world).map(|(_, style)| style.copied()).collect();
    assert_eq!(
        styles.len(),
        5,
        "team code, your name, bot name, the code and the console"
    );
    assert!(
        styles
            .iter()
            .all(|s| s.is_some_and(|s| s.color.luminance() > 0.5))
    );
    assert_eq!(app.world().resource::<Replay>().speed, 1.0);
}

#[test]
fn the_help_pages_open_and_close() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "How to write a bot");
    assert!(common::has_button(&mut app, "Back to the code"));
    let prelude = include_str!("../../coral-script/src/prelude.py");
    let functions: Vec<&str> = prelude
        .lines()
        .filter_map(|line| line.strip_prefix("def "))
        .filter(|def| !def.starts_with('_'))
        .map(|def| &def[..def.find('(').unwrap() + 1])
        .collect();
    let documents_every_function = |shown: &[String]| {
        for function in &functions {
            assert!(
                shown.iter().any(|t| t.starts_with(function)),
                "{function}...) is documented"
            );
        }
    };
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t == "Your first bot"));
    documents_every_function(&shown);

    press(&mut app, "FR");
    app.update();
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t == "Ton premier bot"));
    assert!(!shown.iter().any(|t| t == "Your first bot"));
    documents_every_function(&shown);
    assert!(common::has_button(&mut app, "Retour au code"));

    press(&mut app, "EN");
    app.update();
    assert!(texts(&mut app).iter().any(|t| t == "Your first bot"));
    press(&mut app, "Back to the code");
    assert!(common::has_button(&mut app, "How to write a bot"));
}

#[test]
fn a_tournament_plays_every_seating_and_shows_both_scores() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "Tournament (24 games)");
    app.update();
    app.update();
    let replay = app.world().resource::<Replay>();
    let summary = replay.tournament.as_ref().expect("a tournament replay");
    assert_eq!(summary.games, 24);
    assert!(summary.seat_averages.iter().all(|a| *a > 0.0));
    let shown = texts(&mut app);
    assert!(
        shown
            .iter()
            .any(|t| t.starts_with("Tournament played: 24 games")),
        "{shown:?}"
    );
    assert!(
        shown
            .iter()
            .any(|t| t.starts_with("average ") && t.ends_with("over 24 games"))
    );
}

/// Bevy only activates a button when the pointer is pressed and released on the same entity, so
/// the panel must not rebuild its buttons while a replay plays.
#[test]
fn bot_buttons_survive_replay_frames() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    let find = |app: &mut App| {
        let world = app.world_mut();
        let mut buttons =
            world.query_filtered::<(Entity, &Children), With<bevy::ui_widgets::Button>>();
        let mut texts = world.query::<&Text>();
        buttons
            .iter(world)
            .find(|(_, children)| {
                children
                    .iter()
                    .any(|c| texts.get(world, c).is_ok_and(|t| t.0 == "brute"))
            })
            .map(|(e, _)| e)
    };
    let before = find(&mut app).expect("the bot button");
    app.world_mut().resource_mut::<Replay>().playing = true;
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(find(&mut app), Some(before));
}

/// A click asks for focus with `AcquireFocus`; the code box must take it so typing reaches it.
#[test]
fn clicking_the_code_box_gives_it_keyboard_focus() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, With<coral_view::CodeEditor>>();
    let editor = editors.single(world).unwrap();
    world.trigger(bevy::input_focus::AcquireFocus {
        focused_entity: editor,
        window: Entity::PLACEHOLDER,
    });
    app.update();
    assert_eq!(app.world().resource::<InputFocus>().get(), Some(editor));
}

fn console_text(app: &mut App) -> String {
    let world = app.world_mut();
    let mut boxes = world.query::<(&EditableText, &TextReadWriteMode)>();
    let (text, _) = boxes
        .iter(world)
        .find(|(_, mode)| **mode == TextReadWriteMode::ReadOnly)
        .expect("the console");
    text.editor().raw_text().to_string()
}

#[test]
fn the_console_shows_everything_the_bot_printed_on_the_turn_shown() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "drifter");
    type_code(
        &mut app,
        "import random\n\ndef decide(state):\n    print('turn', state.turn_number)\n    \
         print('moves', len(legal_moves(state)))\n    return random.choice(legal_moves(state))\n",
    );
    press(&mut app, "N");
    press(&mut app, "Play match");
    app.update();
    {
        let mut replay = app.world_mut().resource_mut::<Replay>();
        replay.playing = false;
        replay.cursor = 1;
    }
    app.update();
    app.update();

    let console = console_text(&mut app);
    let mut lines = console.lines();
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("Turn 1 of ") && l.ends_with("(player N):")),
        "{console}"
    );
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("Time: ") && l.contains(" of 2 s, plus ")),
        "{console}"
    );
    assert_eq!(lines.next(), Some("turn 0"), "{console}");
    assert!(
        lines.next().is_some_and(|l| l.starts_with("moves ")),
        "{console}"
    );
}

#[test]
fn each_players_card_shows_the_last_and_the_slowest_turn_so_far() {
    let mut app = app();
    let times = [Some(1500), Some(20), None];
    {
        let mut replay = app.world_mut().resource_mut::<Replay>();
        replay.playing = false;
        let first = replay.turns[0].seat;
        let turns = replay.turns.iter_mut().filter(|t| t.seat == first);
        for (turn, ms) in turns.zip(times) {
            turn.decision.time = ms.map(|ms| TurnTime {
                bot: Duration::from_millis(ms / 2),
                game: Duration::from_millis(ms / 2),
            });
        }
    }
    let mut shown_at = |cursor: usize, expected: &str| {
        app.world_mut().resource_mut::<Replay>().cursor = cursor;
        app.update();
        app.update();
        let shown = texts(&mut app);
        assert!(shown.iter().any(|t| t == expected), "{cursor}: {shown:?}");
    };
    shown_at(0, "time -   slowest -");
    shown_at(1, "time 1.50 s   slowest 1.50 s");
    shown_at(5, "time 20 ms   slowest 1.50 s");
    shown_at(9, "time 20 ms   slowest 1.50 s");
}

fn open_editor_in_window(width: u32) -> App {
    let mut app = app();
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(width, 900),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    app.world_mut().write_message(WindowCreated { window });
    press(&mut app, "Bot editor (E)");
    app.update();
    app
}

fn panel_width(app: &App) -> f32 {
    app.world().resource::<SidePanel>().width
}

fn move_mouse(app: &mut App, x: f32) {
    let world = app.world_mut();
    let mut windows = world.query::<(Entity, &mut Window)>();
    let (window, mut shown) = windows.single_mut(world).unwrap();
    let position = Vec2::new(x, 430.0);
    shown.set_cursor_position(Some(position));
    world.write_message(WindowEvent::CursorMoved(CursorMoved {
        window,
        position,
        delta: None,
    }));
    app.update();
    app.update();
}

fn mouse_button(app: &mut App, state: ButtonState) {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<Entity, With<Window>>();
    let window = windows.single(world).unwrap();
    world.write_message(WindowEvent::MouseButtonInput(MouseButtonInput {
        button: MouseButton::Left,
        state,
        window,
    }));
    app.update();
}

/// Points at the panel's left edge and returns where that is.
fn point_at_edge(app: &mut App) -> f32 {
    let world = app.world_mut();
    let window = world.query::<&Window>().single(world).unwrap().width();
    let edge = window - panel_width(app) + 5.0;
    move_mouse(app, edge);
    edge
}

/// Drags the panel's edge by `x` pixels with the mouse and returns the new width. The reef must
/// not turn meanwhile, even with the mouse over it.
fn drag_edge(app: &mut App, x: f32) -> f32 {
    let edge = point_at_edge(app);
    mouse_button(app, ButtonState::Pressed);
    move_mouse(app, edge + x / 2.0);
    move_mouse(app, edge + x);
    assert!(!app.world().resource::<ViewInput>().pointer);
    mouse_button(app, ButtonState::Released);
    panel_width(app)
}

#[test]
fn dragging_the_edge_resizes_the_panel_and_leaves_room_for_the_cards() {
    let mut app = open_editor_in_window(1500);
    assert_eq!(drag_edge(&mut app, -100.0), 700.0);
    assert_eq!(drag_edge(&mut app, 50.0), 650.0);
    assert_eq!(drag_edge(&mut app, 1000.0), 420.0);
    assert_eq!(drag_edge(&mut app, -30.0), 450.0);
    assert_eq!(drag_edge(&mut app, -2000.0), 960.0);
}

#[test]
fn the_panel_keeps_its_width_when_closed_and_when_the_window_shrinks_for_a_while() {
    let mut app = open_editor_in_window(1500);
    drag_edge(&mut app, -200.0);
    press(&mut app, "Close (E)");
    assert_eq!(app.world().resource::<SidePanel>().width, 0.0);
    press(&mut app, "Bot editor (E)");
    assert_eq!(app.world().resource::<SidePanel>().width, 800.0);

    let mut width_in = |window: f32| {
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        let mut shown = windows.single_mut(world).unwrap();
        shown.resolution.set(window, 900.0);
        let entity = world
            .query_filtered::<Entity, With<Window>>()
            .single(world)
            .unwrap();
        world.write_message(WindowResized {
            window: entity,
            width: window,
            height: 900.0,
        });
        app.update();
        app.update();
        app.world().resource::<SidePanel>().width
    };
    assert_eq!(width_in(1240.0), 700.0);
    assert_eq!(width_in(1000.0), 600.0);
    assert_eq!(width_in(1500.0), 800.0);
}

#[test]
fn double_clicking_the_edge_restores_the_usual_width() {
    let mut app = open_editor_in_window(1500);
    assert_eq!(drag_edge(&mut app, -100.0), 700.0);
    assert_eq!(drag_edge(&mut app, -100.0), 800.0, "two quick drags");
    for expected in [800.0, 600.0] {
        point_at_edge(&mut app);
        mouse_button(&mut app, ButtonState::Pressed);
        mouse_button(&mut app, ButtonState::Released);
        assert_eq!(panel_width(&app), expected);
    }
}
