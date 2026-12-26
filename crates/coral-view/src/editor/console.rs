//! The console under the code: the editor's messages and errors, and what the bot of the turn on
//! the reef printed. The printed lines can be selected and copied, or copied all at once.

use std::time::Duration;

use bevy::clipboard::Clipboard;
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit, TextReadWriteMode};
use bevy::ui_widgets::TextInput;
use coral_script::ScriptLimits;

use super::{
    Action, CODE_BACKGROUND, DIM, ERROR, EditorState, SEAT_LETTERS, Status, button, label, scroll,
};
use crate::Replay;
use crate::replay::format_time;

const BORDER: Color = Color::srgb(0.3, 0.62, 0.68);
const OUTPUT: Color = Color::srgb(0.88, 0.94, 0.97);
const COPIED_FOR: Duration = Duration::from_millis(1500);

#[derive(Component)]
pub(super) struct ConsoleBox;

#[derive(Component)]
pub(super) struct ConsoleOutput;

/// When the Copy button was last pressed, to say "Copied!" for a moment.
#[derive(Resource, Default)]
pub(super) struct CopiedAt(Option<Duration>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CopiedAt>()
        .add_observer(on_copy)
        .add_systems(Update, (show_turn_output, frame_color, copy_label));
}

pub(super) fn spawn_console(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BorderColor::all(BORDER),
            BackgroundColor(CODE_BACKGROUND),
            ConsoleBox,
        ))
        .with_children(|console| {
            console
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label("Console", 14.0, Color::WHITE));
                    row.spawn(button(Action::CopyConsole, "Copy", Color::WHITE));
                });
            console.spawn((label("", 14.0, DIM), Status));
            console
                .spawn((
                    TextInput,
                    EditableText {
                        allow_newlines: true,
                        visible_lines: None,
                        ..EditableText::new(turn_report(None, 0, 0))
                    },
                    TextReadWriteMode::ReadOnly,
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(OUTPUT),
                    super::cursor_style(),
                    Node {
                        width: percent(100),
                        height: px(84),
                        ..default()
                    },
                    ConsoleOutput,
                ))
                .observe(scroll::on_wheel);
        });
}

/// What the console says about the turn on the reef: the bot that played it, everything it
/// printed, its error and how long it took.
pub(super) fn turn_report(
    turn: Option<(&str, usize, &coral_script::Turn)>,
    at: usize,
    of: usize,
) -> String {
    let Some((name, seat, turn)) = turn else {
        return "What your bot prints with print() shows here, turn by turn. \
                Pause with Space and step with the arrow keys."
            .into();
    };
    let mut report = format!(
        "Turn {at} of {of} - {name} (player {}):",
        SEAT_LETTERS[seat]
    );
    match turn.decision.time {
        Some(time) => report.push_str(&format!(
            "\nTime: {} of {} s, plus {} in game functions",
            format_time(time.bot),
            ScriptLimits::default().max_duration.as_secs_f64(),
            format_time(time.game)
        )),
        None => report.push_str("\nNo legal move: the bot was not asked"),
    }
    let printed = turn.decision.output.trim_end();
    if printed.is_empty() {
        report.push_str("\n(printed nothing)");
    } else {
        report.push('\n');
        report.push_str(printed);
    }
    if let Some(error) = &turn.decision.error {
        report.push_str(&format!("\nError: {error}"));
    }
    report
}

fn current_report(replay: &Replay) -> String {
    let turn = replay.last_turn().map(|turn| {
        let seat = turn.seat.index();
        (replay.seats[seat].name.as_str(), seat, turn)
    });
    turn_report(turn, replay.cursor, replay.turns.len())
}

fn show_turn_output(
    replay: Res<Replay>,
    mut shown: Local<String>,
    mut outputs: Query<&mut EditableText, With<ConsoleOutput>>,
) {
    let report = current_report(&replay);
    if *shown == report {
        return;
    }
    if let Ok(mut output) = outputs.single_mut() {
        output.queue_edit(TextEdit::SelectAll);
        output.queue_edit(TextEdit::Insert(report.as_str().into()));
        output.queue_edit(TextEdit::TextStart(false));
        *shown = report;
    }
}

fn frame_color(
    state: Res<EditorState>,
    replay: Res<Replay>,
    mut frames: Query<&mut BorderColor, With<ConsoleBox>>,
) {
    let error = state.status_is_error
        || replay
            .last_turn()
            .is_some_and(|turn| turn.decision.error.is_some());
    let wanted = BorderColor::all(if error { ERROR } else { BORDER });
    for mut frame in &mut frames {
        frame.set_if_neq(wanted);
    }
}

/// Copies the console: the editor's message, then the turn's report.
fn copy_console(
    state: &EditorState,
    replay: &Replay,
    clipboard: &mut Clipboard,
    copied: &mut CopiedAt,
    now: Duration,
) {
    let mut text = state.status.clone();
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(&current_report(replay));
    if clipboard.set_text(text).is_ok() {
        copied.0 = Some(now);
    }
}

fn copy_label(
    time: Res<Time>,
    copied: Res<CopiedAt>,
    buttons: Query<(&Action, &Children)>,
    mut texts: Query<&mut Text>,
) {
    let recent = copied
        .0
        .is_some_and(|at| time.elapsed().saturating_sub(at) < COPIED_FOR);
    let wanted = if recent { "Copied!" } else { "Copy" };
    for (action, children) in &buttons {
        if *action != Action::CopyConsole {
            continue;
        }
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child)
                && text.0 != wanted
            {
                text.0 = wanted.into();
            }
        }
    }
}

pub(super) fn on_copy(
    event: On<bevy::ui_widgets::Activate>,
    actions: Query<&Action>,
    state: Res<EditorState>,
    replay: Res<Replay>,
    time: Res<Time>,
    mut clipboard: ResMut<Clipboard>,
    mut copied: ResMut<CopiedAt>,
) {
    if actions.get(event.entity) == Ok(&Action::CopyConsole) {
        copy_console(&state, &replay, &mut clipboard, &mut copied, time.elapsed());
    }
}
