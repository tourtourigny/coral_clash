//! Helpers to drive the bot editor headless, the way a player would.
#![allow(dead_code)]

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::text::{EditableText, TextEdit};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use coral_rules::{PLAYERS, Rules, RulesConfig};
use coral_script::{BotScript, play_game, seats_for};
use coral_view::{
    BotEditorPlugin, BotLibrary, CoralViewPlugin, Online, OnlineReply, OnlineRequest, Replay,
    TeamField,
};

const DRIFTER: &str = include_str!("../../../../bots/level1_drifter.py");

pub fn app() -> App {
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

pub fn press(app: &mut App, label: &str) {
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

fn type_into(app: &mut App, editor: Entity, code: &str) {
    let world = app.world_mut();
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

fn code_editor(app: &mut App) -> Entity {
    let world = app.world_mut();
    let mut editors = world.query_filtered::<Entity, (With<EditableText>, Without<TeamField>)>();
    editors.single(world).unwrap()
}

/// Replaces the code in the editor.
pub fn type_code(app: &mut App, code: &str) {
    let editor = code_editor(app);
    type_into(app, editor, code);
}

/// Replaces the text in one of the team section's boxes.
pub fn type_field(app: &mut App, field: TeamField, text: &str) {
    let world = app.world_mut();
    let mut fields = world.query::<(Entity, &TeamField)>();
    let entity = fields
        .iter(world)
        .find(|(_, f)| **f == field)
        .map(|(e, _)| e)
        .unwrap();
    type_into(app, entity, text);
}

pub fn editor_text(app: &mut App) -> String {
    let editor = code_editor(app);
    app.world()
        .get::<EditableText>(editor)
        .unwrap()
        .editor()
        .raw_text()
        .to_string()
}

/// The requests the editor sent since the last call.
pub fn requests(app: &mut App) -> Vec<OnlineRequest> {
    std::mem::take(&mut app.world_mut().resource_mut::<Online>().outbox)
}

/// Answers as the server would, and lets the editor show the answer.
pub fn reply(app: &mut App, reply: OnlineReply) {
    app.world().resource::<Online>().deliver(reply);
    app.update();
    app.update();
}

pub fn has_button(app: &mut App, label: &str) -> bool {
    let world = app.world_mut();
    let mut buttons = world.query_filtered::<&Children, With<Button>>();
    let mut texts = world.query::<&Text>();
    buttons.iter(world).any(|children| {
        children
            .iter()
            .any(|c| texts.get(world, c).is_ok_and(|t| t.0 == label))
    })
}

pub fn texts(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<&Text>();
    texts.iter(world).map(|t| t.0.clone()).collect()
}
