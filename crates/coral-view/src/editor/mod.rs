//! The bot editor: a side panel listing every bot, a code editor for the selected one, and a
//! match runner that puts any four bots on the reef. Players who join a team also see the team's
//! bots and save their work for the team (see [`team`]).

mod code_view;
mod console;
mod help;
mod paste;
mod resize;
mod scroll;
mod team;

use bevy::input_focus::InputFocus;
use bevy::input_focus::{AcquireFocus, FocusCause};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button, TextInput};
use bevy::window::PrimaryWindow;
use coral_rules::{PLAYERS, PlayerId};
use coral_script::{BotScript, play_game, seats_for};

use crate::online::Online;
use crate::replay::{Replay, SidePanel, ViewInput, tournament_replay};
use crate::scene::color_of;
pub use paste::PastedText;
use resize::PanelWidth;
use team::{InputField, InputValues, TeamState};
pub use team::{InputField as TeamField, TeamCopy};

const BACKGROUND: Color = Color::srgba(0.02, 0.07, 0.13, 0.96);
const CODE_BACKGROUND: Color = Color::srgb(0.01, 0.04, 0.08);
const BUTTON: Color = Color::srgb(0.09, 0.2, 0.3);
const BUTTON_HOVER: Color = Color::srgb(0.14, 0.3, 0.42);
const BUTTON_SELECTED: Color = Color::srgb(0.2, 0.45, 0.55);
const TEAM_BOT: Color = Color::srgb(1.0, 0.8, 0.65);
const SAVE: Color = Color::srgb(0.16, 0.55, 0.3);
const SAVE_HOVER: Color = Color::srgb(0.22, 0.68, 0.38);
const SEPARATOR: Color = Color::srgba(0.55, 0.7, 0.8, 0.25);
const DIM: Color = Color::srgb(0.55, 0.7, 0.8);
const ERROR: Color = Color::srgb(1.0, 0.55, 0.5);
const HELP: Color = Color::srgb(0.85, 0.36, 0.33);
const HELP_HOVER: Color = Color::srgb(0.95, 0.46, 0.4);
const WARNING: Color = Color::srgb(0.78, 0.36, 0.1);
const WARNING_HOVER: Color = Color::srgb(0.9, 0.46, 0.16);
const WARNING_TEXT: Color = Color::srgb(1.0, 0.72, 0.45);
const SEAT_LETTERS: [&str; PLAYERS] = ["N", "E", "S", "W"];

/// The bots every player starts with: random, greedy on cells, and greedy on points.
pub const EXAMPLE_BOTS: [(&str, &str); 3] = [
    ("drifter", include_str!("../../../../bots/drifter.py")),
    ("brute", include_str!("../../../../bots/brute.py")),
    (
        "pearl_diver",
        include_str!("../../../../bots/pearl_diver.py"),
    ),
];

/// The code a new bot starts from.
const NEW_BOT_TEMPLATE: &str = coral_script::NEW_BOT;

/// A cursor and selection that show up on the editor's dark backgrounds.
fn cursor_style() -> TextCursorStyle {
    TextCursorStyle {
        color: Color::srgb(0.95, 0.85, 0.4),
        selection_color: Color::srgba(0.3, 0.55, 0.85, 0.45),
        unfocused_selection_color: Color::NONE,
        selected_text_color: None,
        ..default()
    }
}

/// One bot in the editor: the code it started with and the code as edited.
#[derive(Clone, Debug)]
pub struct LibraryBot {
    pub name: String,
    pub original: String,
    pub source: String,
    /// Set for a bot that lives in a team.
    pub team: Option<TeamCopy>,
}

impl LibraryBot {
    pub fn new(name: impl Into<String>, source: impl Into<String>) -> Self {
        let source = source.into();
        Self {
            name: name.into(),
            original: source.clone(),
            source,
            team: None,
        }
    }

    fn edited(&self) -> bool {
        self.source != self.original
    }
}

/// Every bot the editor knows, and which of them sits in each seat for the next match.
#[derive(Resource, Clone, Debug)]
pub struct BotLibrary {
    pub bots: Vec<LibraryBot>,
    pub seats: [usize; PLAYERS],
}

impl BotLibrary {
    /// The example bots plus `extra` files, with `seats` naming a bot per seat by name.
    /// Unknown seat names fall back to the first example bot.
    pub fn new(extra: Vec<LibraryBot>, seats: [&str; PLAYERS]) -> Self {
        let mut bots: Vec<LibraryBot> = EXAMPLE_BOTS
            .iter()
            .map(|(name, source)| LibraryBot::new(*name, *source))
            .collect();
        for bot in extra {
            match bots.iter_mut().find(|b| b.name == bot.name) {
                Some(existing) => *existing = bot,
                None => bots.push(bot),
            }
        }
        let seats = seats.map(|name| bots.iter().position(|b| b.name == name).unwrap_or(0));
        Self { bots, seats }
    }
}

/// Starts the app with the editor open.
#[derive(Resource, Clone, Copy, Default)]
pub struct EditorStartsOpen(pub bool);

#[derive(Resource)]
struct EditorState {
    open: bool,
    /// The bot whose code is in the editor.
    selected: usize,
    status: String,
    status_is_error: bool,
    /// A match or tournament was asked for; it runs next frame, once "Playing..." has been drawn.
    match_requested: Option<MatchKind>,
    /// The help pages are shown instead of the code.
    help: bool,
    /// The language of the help pages.
    language: help::Language,
    seed: u64,
    /// The bot list, seats or status changed and need redrawing.
    dirty: bool,
    team: TeamState,
    /// Text to put in the bot name box (after the selection or a name changed).
    name_box: Option<String>,
    /// The game the panel was last drawn for: redrawn only when a new one replaces it, since
    /// rebuilding the buttons every frame of a replay would swallow clicks.
    drawn_replay: Option<u64>,
}

impl EditorState {
    /// Selects bot `i` and shows its name in the bot name box.
    fn select(&mut self, i: usize, library: &BotLibrary) {
        self.selected = i;
        self.name_box = Some(library.bots[i].name.clone());
    }

    fn info(&mut self, message: impl Into<String>) {
        self.status = message.into();
        self.status_is_error = false;
    }

    fn error(&mut self, message: impl Into<String>) {
        self.status = message.into();
        self.status_is_error = true;
    }
}

/// Removes the bots `keep` rejects, keeping the seats and the selection on the same bots (or on
/// the first bot when theirs is gone).
fn remove_bots(
    state: &mut EditorState,
    library: &mut BotLibrary,
    keep: impl Fn(&LibraryBot) -> bool,
) {
    let mut new_index = Vec::with_capacity(library.bots.len());
    let mut kept = Vec::new();
    for bot in library.bots.drain(..) {
        if keep(&bot) {
            new_index.push(Some(kept.len()));
            kept.push(bot);
        } else {
            new_index.push(None);
        }
    }
    library.bots = kept;
    for seat in &mut library.seats {
        *seat = new_index[*seat].unwrap_or(0);
    }
    let selected = new_index[state.selected].unwrap_or(0);
    state.select(selected, library);
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Open,
    Close,
    Select(usize),
    Seat(usize),
    Revert,
    Play,
    Join,
    Leave,
    Refresh,
    SwitchTeam(usize),
    SaveTeam,
    History,
    CloseHistory,
    LoadVersion(i64),
    ConfirmLoad,
    CancelLoad,
    LoadTheirs,
    Overwrite,
    NewBot,
    Clone,
    Rename,
    Help,
    Language(help::Language),
    Tournament,
    CopyConsole,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MatchKind {
    Single,
    /// Every seating of the four seated bots (24 games).
    Tournament,
}

/// Colours of a button that does not use the standard ones.
#[derive(Component, Clone, Copy)]
struct Palette {
    idle: Color,
    hover: Color,
}

/// A thin line between sections of the panel.
fn separator() -> impl Bundle {
    (
        Node {
            height: px(1),
            margin: UiRect::vertical(px(2)),
            ..default()
        },
        BackgroundColor(SEPARATOR),
    )
}

#[derive(Component)]
struct CodePane;

#[derive(Component)]
struct HelpLabel;

/// `base`, or `base_2`, `base_3`... whichever no bot is called yet.
fn unique_name(library: &BotLibrary, base: &str) -> String {
    let taken = |name: &str| library.bots.iter().any(|b| b.name == name);
    if !taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base}_{n}"))
        .find(|name| !taken(name))
        .expect("a free name")
}

/// What a button's colour depends on.
type ButtonLook = (
    &'static Hovered,
    Has<Pressed>,
    &'static Action,
    &'static mut BackgroundColor,
    Option<&'static Palette>,
);

#[derive(Component)]
struct Panel;

#[derive(Component)]
struct Menu;

#[derive(Component)]
struct BotList;

#[derive(Component)]
struct SeatRow;

#[derive(Component)]
pub(super) struct Status;

#[derive(Component)]
struct EditorTitle;

#[derive(Component)]
pub struct CodeEditor;

pub struct BotEditorPlugin;

impl Plugin for BotEditorPlugin {
    fn build(&self, app: &mut App) {
        paste::plugin(app);
        console::plugin(app);
        resize::plugin(app);
        if !app.world().contains_resource::<BotLibrary>() {
            app.insert_resource(BotLibrary::new(
                Vec::new(),
                ["drifter", "brute", "pearl_diver", "brute"],
            ));
        }
        let open = app
            .world()
            .get_resource::<EditorStartsOpen>()
            .is_some_and(|o| o.0);
        let selected = app
            .world()
            .get_resource::<BotLibrary>()
            .map_or(0, |l| l.seats[0]);
        app.insert_resource(EditorState {
            open,
            selected,
            status: "Edit a bot, choose its player, then Play match. Edits last until you quit."
                .into(),
            status_is_error: false,
            match_requested: None,
            help: false,
            language: help::Language::default(),
            seed: 1,
            dirty: true,
            team: TeamState::default(),
            name_box: None,
            drawn_replay: None,
        })
        .init_resource::<Online>()
        .add_systems(Startup, spawn_editor)
        .add_observer(on_activate)
        .add_observer(focus_clicked_text)
        .add_systems(
            Update,
            (
                (
                    button_colors,
                    sync_name_box,
                    hotkeys,
                    team::handle_replies,
                    run_match,
                )
                    .chain(),
                editor_keys,
                route_input,
                scroll::update_scroll_bars,
                code_view::sync_code_view,
                help::show_pages,
                (show_panel, redraw).after(run_match),
            ),
        );
    }
}

fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// A big green button, for the action that keeps work.
fn save_button(action: Action, text: impl Into<String>) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            padding: UiRect::axes(px(18), px(9)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(SAVE),
        Palette {
            idle: SAVE,
            hover: SAVE_HOVER,
        },
        children![label(text, 16.0, Color::WHITE)],
    )
}

/// An orange button, for an action that replaces someone's work.
fn warning_button(action: Action, text: impl Into<String>) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            padding: UiRect::axes(px(9), px(5)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(WARNING),
        Palette {
            idle: WARNING,
            hover: WARNING_HOVER,
        },
        children![label(text, 13.0, Color::WHITE)],
    )
}

fn button(action: Action, text: impl Into<String>, color: Color) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            padding: UiRect::axes(px(9), px(5)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(BUTTON),
        children![label(text, 13.0, color)],
    )
}

fn spawn_editor(
    mut commands: Commands,
    library: Res<BotLibrary>,
    state: Res<EditorState>,
    width: Res<PanelWidth>,
) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: percent(42),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(8)),
                border_radius: BorderRadius::left(px(8)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.09, 0.16, 0.78)),
            Menu,
        ))
        .with_children(|menu| {
            menu.spawn(label("Menu", 12.0, DIM));
            menu.spawn(button(Action::Open, "Bot editor (E)", Color::WHITE));
            menu.spawn(button(Action::Play, "New match (N)", Color::WHITE));
        });

    let selected = &library.bots[state.selected];
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(0),
                bottom: px(0),
                width: px(width.shown),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                padding: UiRect::all(px(12)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BACKGROUND),
            GlobalZIndex(10),
            Panel,
        ))
        .with_children(|panel| {
            resize::spawn_handle(panel);
            panel
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label("Bot editor", 20.0, Color::WHITE));
                    row.spawn(Node {
                        column_gap: px(6),
                        ..default()
                    })
                    .with_children(|buttons| {
                        buttons.spawn((
                            Button,
                            Hovered::default(),
                            Action::Help,
                            Node {
                                padding: UiRect::axes(px(9), px(5)),
                                border_radius: BorderRadius::all(px(5)),
                                ..default()
                            },
                            BackgroundColor(HELP),
                            Palette {
                                idle: HELP,
                                hover: HELP_HOVER,
                            },
                            children![(label("How to write a bot", 14.0, Color::WHITE), HelpLabel)],
                        ));
                        buttons.spawn(button(Action::Close, "Close (E)", Color::WHITE));
                    });
                });
            team::spawn_team_rows(panel);
            panel.spawn(label("Bots - click one to edit it", 12.0, DIM));
            panel.spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(6),
                    row_gap: px(6),
                    ..default()
                },
                BotList,
            ));
            panel
                .spawn(Node {
                    column_gap: px(6),
                    row_gap: px(4),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label("Bot name", 13.0, DIM));
                    row.spawn(team::input(InputField::BotName, 170.0, 40, &selected.name));
                    row.spawn(button(Action::Rename, "Rename", Color::WHITE));
                    row.spawn(button(Action::NewBot, "New bot", Color::WHITE));
                    row.spawn(button(Action::Clone, "Clone", Color::WHITE));
                });
            team::spawn_history(panel);
            panel.spawn((label("", 14.0, Color::WHITE), EditorTitle));
            panel
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        min_height: px(0),
                        padding: UiRect {
                            left: px(2),
                            right: px(16),
                            top: px(8),
                            bottom: px(8),
                        },
                        border_radius: BorderRadius::all(px(6)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(CODE_BACKGROUND),
                    CodePane,
                ))
                .with_children(|pane| {
                    let code = code_view::spawn_code_area(
                        pane,
                        (
                            TextInput,
                            EditableText {
                                allow_newlines: true,
                                visible_lines: None,
                                ..EditableText::new(&selected.source)
                            },
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::NONE),
                            TextLayout::no_wrap(),
                            cursor_style(),
                            Node {
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            CodeEditor,
                        ),
                    );
                    pane.spawn(scroll::scroll_bar(code)).with_children(|bar| {
                        bar.spawn(scroll::thumb()).observe(scroll::on_thumb_drag);
                    });
                });
            help::spawn_help(panel);
            console::spawn_console(panel);
            team::spawn_save_rows(panel);
            panel.spawn(separator());
            panel
                .spawn(Node {
                    column_gap: px(6),
                    row_gap: px(4),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label("Play as player", 13.0, DIM));
                    for (seat, letter) in SEAT_LETTERS.into_iter().enumerate() {
                        row.spawn(button(Action::Seat(seat), letter, Color::WHITE));
                    }
                    row.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    });
                    row.spawn(button(Action::Revert, "Revert edits", Color::WHITE));
                });
            panel.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                SeatRow,
            ));
            panel.spawn(separator());
            panel
                .spawn(Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(button(Action::Play, "Play match", Color::WHITE));
                    row.spawn(button(
                        Action::Tournament,
                        "Tournament (24 games)",
                        Color::WHITE,
                    ));
                });
        });
}

fn button_colors(
    state: Res<EditorState>,
    library: Res<BotLibrary>,
    mut buttons: Query<ButtonLook, With<Button>>,
) {
    for (hovered, pressed, action, mut color, palette) in &mut buttons {
        let active = hovered.get() || pressed;
        if let Some(palette) = palette {
            let wanted = if active { palette.hover } else { palette.idle };
            color.set_if_neq(BackgroundColor(wanted));
            continue;
        }
        let selected = match *action {
            Action::Select(i) => i == state.selected,
            Action::Seat(seat) => library.seats[seat] == state.selected,
            Action::Language(language) => language == state.language,
            _ => false,
        };
        let wanted = if active {
            BUTTON_HOVER
        } else if selected {
            BUTTON_SELECTED
        } else {
            BUTTON
        };
        color.set_if_neq(BackgroundColor(wanted));
    }
}

fn editor_text(editors: &Query<&mut EditableText, With<CodeEditor>>) -> Option<String> {
    editors
        .single()
        .ok()
        .map(|e| e.editor().raw_text().to_string())
}

/// Copies the editor's text into the selected bot.
fn store_edits(
    state: &EditorState,
    library: &mut BotLibrary,
    editors: &Query<&mut EditableText, With<CodeEditor>>,
) {
    if let Some(text) = editor_text(editors) {
        library.bots[state.selected].source = text;
    }
}

fn load_into_editor(source: &str, editors: &mut Query<&mut EditableText, With<CodeEditor>>) {
    if let Ok(mut editor) = editors.single_mut() {
        editor.queue_edit(TextEdit::SelectAll);
        editor.queue_edit(TextEdit::Insert(source.into()));
        editor.queue_edit(TextEdit::TextStart(false));
    }
}

fn apply(
    action: Action,
    state: &mut EditorState,
    library: &mut BotLibrary,
    editors: &mut Query<&mut EditableText, With<CodeEditor>>,
    online: &mut Online,
    inputs: &InputValues,
) {
    store_edits(state, library, editors);
    state.dirty = true;
    if team::apply_team(action, state, library, online, inputs) {
        return;
    }
    match action {
        Action::Open => state.open = true,
        Action::Close => state.open = false,
        Action::Select(i) => {
            state.help = false;
            state.select(i, library);
            load_into_editor(&library.bots[i].source, editors);
        }
        Action::NewBot => {
            let name = unique_name(library, "my_bot");
            library
                .bots
                .push(LibraryBot::new(name.clone(), NEW_BOT_TEMPLATE));
            state.select(library.bots.len() - 1, library);
            load_into_editor(NEW_BOT_TEMPLATE, editors);
            state.info(format!(
                "Created {name} from the template. Rename it in the Bot name box."
            ));
        }
        Action::Clone => {
            let from = &library.bots[state.selected];
            let name = unique_name(library, &format!("{}_copy", from.name));
            let source = from.source.clone();
            let from_name = from.name.clone();
            library.bots.push(LibraryBot::new(name.clone(), source));
            state.select(library.bots.len() - 1, library);
            state.info(format!("{name} is a copy of {from_name}."));
        }
        Action::Rename => {
            let wanted = inputs.bot_name.trim().to_string();
            let bot = &library.bots[state.selected];
            if wanted.is_empty() {
                state.error("Type the new name in the Bot name box first.");
            } else if wanted == bot.name {
                state.info("That is already its name.");
            } else if let Some(copy) = &bot.team {
                online.send(crate::online::OnlineRequest::Rename {
                    bot: copy.bot_id.clone(),
                    name: wanted.clone(),
                });
                state.info(format!("Renaming to {wanted}..."));
            } else if library.bots.iter().any(|b| b.name == wanted) {
                state.error(format!("A bot is already called {wanted}."));
            } else {
                let old = std::mem::replace(&mut library.bots[state.selected].name, wanted.clone());
                state.info(format!("Renamed {old} to {wanted}."));
            }
        }
        Action::Seat(seat) => library.seats[seat] = state.selected,
        Action::Revert => {
            let bot = &mut library.bots[state.selected];
            bot.source = bot.original.clone();
            load_into_editor(&bot.source, editors);
        }
        Action::Play => {
            state.match_requested = Some(MatchKind::Single);
            state.info("Playing the match...");
        }
        Action::Tournament => {
            state.match_requested = Some(MatchKind::Tournament);
            state.info("Playing 24 games, one for every order of the four players...");
        }
        Action::Help => state.help = !state.help,
        Action::Language(language) => state.language = language,
        Action::CopyConsole => {}
        _ => {}
    }
}

/// What the team section's text boxes hold.
fn input_values(inputs: &Query<(&EditableText, &InputField), Without<CodeEditor>>) -> InputValues {
    let mut values = InputValues::default();
    for (text, field) in inputs {
        let value = text.editor().raw_text().to_string();
        match field {
            InputField::Code => values.code = value,
            InputField::Name => values.name = value,
            InputField::BotName => values.bot_name = value,
        }
    }
    values
}

/// Shows the selected bot's name in the bot name box after the selection or a name changed.
fn sync_name_box(
    mut state: ResMut<EditorState>,
    mut inputs: Query<(&mut EditableText, &InputField), Without<CodeEditor>>,
) {
    let Some(name) = state.name_box.take() else {
        return;
    };
    for (mut text, field) in &mut inputs {
        if *field == InputField::BotName {
            text.queue_edit(TextEdit::SelectAll);
            text.queue_edit(TextEdit::Insert(name.as_str().into()));
        }
    }
}

/// Gives keyboard focus to a text box when it is clicked. Bevy only hands focus to entities with a
/// `TabIndex`, through its tab navigation, which would also take the Tab key the code editor
/// uses to indent.
fn focus_clicked_text(
    mut event: On<AcquireFocus>,
    text_boxes: Query<(), With<TextInput>>,
    mut focus: ResMut<InputFocus>,
) {
    let entity = event.focused_entity;
    if text_boxes.contains(entity) {
        event.propagate(false);
        if focus.get() != Some(entity) {
            focus.set(entity, FocusCause::Pressed);
        }
    }
}

/// A button was clicked (or pressed with Enter or Space while focused).
fn on_activate(
    event: On<Activate>,
    actions: Query<&Action>,
    mut state: ResMut<EditorState>,
    mut library: ResMut<BotLibrary>,
    mut online: ResMut<Online>,
    mut editors: Query<&mut EditableText, With<CodeEditor>>,
    inputs: Query<(&EditableText, &InputField), Without<CodeEditor>>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    let values = input_values(&inputs);
    apply(
        action,
        &mut state,
        &mut library,
        &mut editors,
        &mut online,
        &values,
    );
}

fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    input: Res<ViewInput>,
    mut state: ResMut<EditorState>,
    mut library: ResMut<BotLibrary>,
    mut online: ResMut<Online>,
    mut editors: Query<&mut EditableText, With<CodeEditor>>,
) {
    if !input.keyboard {
        return;
    }
    let none = InputValues::default();
    if keys.just_pressed(KeyCode::KeyE) {
        let action = if state.open {
            Action::Close
        } else {
            Action::Open
        };
        apply(
            action,
            &mut state,
            &mut library,
            &mut editors,
            &mut online,
            &none,
        );
    }
    if keys.just_pressed(KeyCode::KeyN) {
        apply(
            Action::Play,
            &mut state,
            &mut library,
            &mut editors,
            &mut online,
            &none,
        );
    }
}

/// Plays a match between the seated bots and shows it in place of the current game.
fn run_match(
    mut commands: Commands,
    mut state: ResMut<EditorState>,
    library: Res<BotLibrary>,
    replay: Res<Replay>,
    mut frames_waited: Local<u8>,
) {
    let Some(kind) = state.match_requested else {
        return;
    };
    // Let one frame draw "Playing the match..." before the game blocks this one.
    if *frames_waited == 0 {
        *frames_waited = 1;
        return;
    }
    *frames_waited = 0;
    state.match_requested = None;
    state.dirty = true;

    let rules = replay.rules.clone();
    let seed = state.seed;
    state.seed += 1;
    if kind == MatchKind::Tournament {
        let sources: [String; PLAYERS] = library
            .seats
            .map(|index| library.bots[index].source.clone());
        match tournament_replay(rules, &sources, 1, seed) {
            Ok(replay) => {
                let summary = replay.tournament.as_ref().expect("a tournament replay");
                state.info(format!(
                    "Tournament played: {} games. Averages: {}. Showing game {}.",
                    summary.games,
                    summary
                        .standings
                        .iter()
                        .map(|s| format!("{} {:.1}", summary.names[s.entrant], s.average))
                        .collect::<Vec<_>>()
                        .join(", "),
                    summary.game_number
                ));
                commands.insert_resource(replay);
            }
            Err((entrant, error)) => {
                let bot = &library.bots[library.seats[entrant]];
                state.error(format!(
                    "{} (player {}): {error}",
                    bot.name, SEAT_LETTERS[entrant]
                ));
            }
        }
        return;
    }
    let mut bots = Vec::new();
    for (seat, &index) in library.seats.iter().enumerate() {
        let bot = &library.bots[index];
        match BotScript::compile(&rules, &bot.source, seed * 10 + seat as u64) {
            Ok(script) => bots.push(script),
            Err(error) => {
                state.status = format!("{} (player {}): {error}", bot.name, SEAT_LETTERS[seat]);
                state.status_is_error = true;
                return;
            }
        }
    }
    let mut bots: [BotScript; PLAYERS] = bots.try_into().expect("four bots");
    let seats = seats_for(&bots);
    let (_, turns) = play_game(&rules, &mut bots);
    let errors: Vec<String> = turns
        .iter()
        .filter_map(|t| {
            t.decision
                .error
                .as_ref()
                .map(|e| format!("{}: {e}", seats[t.seat.index()].name))
        })
        .collect();
    let replay = Replay::new(rules, seats, turns);
    let scores = replay
        .rules
        .scores(replay.states.last().expect("final state"));
    state.status = match errors.first() {
        Some(first) => format!(
            "Match {seed} played, with {} bot errors (those turns were passes). First: {first}",
            errors.len()
        ),
        None => format!(
            "Match {seed} played: {}",
            PlayerId::ALL
                .map(|p| format!("{} {}", replay.seats[p.index()].name, scores[p.index()]))
                .join(", ")
        ),
    };
    state.status_is_error = !errors.is_empty();
    commands.insert_resource(replay);
}

/// Tab indents by four spaces, and a new line keeps the indentation of the line above (one level
/// more after a `:`).
fn editor_keys(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    mut editors: Query<(Entity, &mut EditableText), With<CodeEditor>>,
) {
    let Ok((entity, mut editor)) = editors.single_mut() else {
        return;
    };
    if focus.get() != Some(entity) {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        editor.queue_edit(TextEdit::Insert("    ".into()));
    }
    let newline = editor
        .pending_edits
        .iter()
        .position(|e| matches!(e, TextEdit::Insert(s) if s.as_str() == "\n"));
    if let Some(at) = newline {
        let text = editor.editor().raw_text();
        let cursor = editor
            .editor()
            .raw_selection()
            .focus()
            .index()
            .min(text.len());
        let line_start = text[..cursor].rfind('\n').map_or(0, |i| i + 1);
        let line = &text[line_start..cursor];
        let mut indent: String = line.chars().take_while(|c| *c == ' ').collect();
        if line.trim_end().ends_with(':') {
            indent.push_str("    ");
        }
        editor.pending_edits[at] = TextEdit::Insert(format!("\n{indent}").into());
    }
}

/// Keeps typing and pointing in the editor from also moving the replay and the camera, and
/// leaves the text boxes when the reef is clicked.
fn route_input(
    state: Res<EditorState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut focus: ResMut<InputFocus>,
    mut input: ResMut<ViewInput>,
    size: Res<PanelWidth>,
    mut panel_width: ResMut<SidePanel>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let width = if state.open { size.shown } else { 0.0 };
    if panel_width.width != width {
        panel_width.width = width;
    }
    let over_panel = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position().map(|c| c.x > w.width() - width))
        .unwrap_or(false);
    let editing = focus.get().is_some();
    if editing && !over_panel && mouse.just_pressed(MouseButton::Left) {
        focus.clear();
    }
    let wanted = ViewInput {
        keyboard: focus.get().is_none(),
        pointer: !over_panel && !size.dragging(),
    };
    if input.keyboard != wanted.keyboard || input.pointer != wanted.pointer {
        *input = wanted;
    }
}

type PaneFilter = (Without<Panel>, Without<Menu>);

fn show_panel(
    state: Res<EditorState>,
    mut panels: Query<&mut Node, (With<Panel>, Without<Menu>)>,
    mut menus: Query<&mut Node, (With<Menu>, Without<Panel>)>,
    mut code: Query<&mut Node, (With<CodePane>, Without<help::HelpPane>, PaneFilter)>,
    mut help: Query<&mut Node, (With<help::HelpPane>, Without<CodePane>, PaneFilter)>,
) {
    let (code_display, help_display) = if state.help {
        (Display::None, Display::Flex)
    } else {
        (Display::Flex, Display::None)
    };
    for mut node in &mut code {
        if node.display != code_display {
            node.display = code_display;
        }
    }
    for mut node in &mut help {
        if node.display != help_display {
            node.display = help_display;
        }
    }
    let (panel, menu) = if state.open {
        (Display::Flex, Display::None)
    } else {
        (Display::None, Display::Flex)
    };
    for mut node in &mut panels {
        if node.display != panel {
            node.display = panel;
        }
    }
    for mut node in &mut menus {
        if node.display != menu {
            node.display = menu;
        }
    }
}

/// The entities the redraw fills in.
#[derive(bevy::ecs::system::SystemParam)]
struct Rows<'w, 's> {
    lists: Query<'w, 's, Entity, With<BotList>>,
    seat_rows: Query<'w, 's, Entity, With<SeatRow>>,
    status: Query<'w, 's, Entity, With<Status>>,
    title: Query<'w, 's, Entity, With<EditorTitle>>,
    join: Query<'w, 's, Entity, With<team::JoinRow>>,
    info: Query<'w, 's, Entity, With<team::TeamInfo>>,
    save: Query<'w, 's, Entity, With<team::SaveRow>>,
    help_label: Query<'w, 's, Entity, With<HelpLabel>>,
    save_buttons: Query<'w, 's, Entity, With<team::SaveButtons>>,
    conflict: Query<'w, 's, Entity, With<team::ConflictRow>>,
    history: Query<'w, 's, Entity, With<team::HistoryList>>,
}

/// Whether a bot shows in the list: every local bot, and the bots of the team shown.
fn listed(state: &EditorState, bot: &LibraryBot) -> bool {
    match &bot.team {
        None => true,
        Some(copy) => state.team.team().is_some_and(|t| t.id == copy.team_id),
    }
}

#[allow(clippy::too_many_arguments)]
fn redraw(
    mut commands: Commands,
    mut state: ResMut<EditorState>,
    library: Res<BotLibrary>,
    replay: Res<Replay>,
    online: Res<Online>,
    rows: Rows,
    mut texts: Query<(&mut Text, &mut TextColor)>,
    mut nodes: Query<&mut Node, team::TeamNodes>,
) {
    if !state.dirty && state.drawn_replay == Some(replay.id) {
        return;
    }
    state.dirty = false;
    state.drawn_replay = Some(replay.id);

    if let Ok(list) = rows.lists.single() {
        commands.entity(list).despawn_children();
        commands.entity(list).with_children(|list| {
            for (i, bot) in library.bots.iter().enumerate() {
                if bot.team.is_some() || !listed(&state, bot) {
                    continue;
                }
                let name = if bot.edited() {
                    format!("{} *", bot.name)
                } else {
                    bot.name.clone()
                };
                list.spawn(button(Action::Select(i), name, Color::WHITE));
            }
            if let Some(team) = state.team.team() {
                list.spawn(Node {
                    width: percent(100),
                    ..default()
                })
                .with_child(label(format!("{} bots", team.name), 12.0, DIM));
                let mut any = false;
                for (i, bot) in library.bots.iter().enumerate() {
                    if let Some(copy) = bot.team.as_ref().filter(|_| listed(&state, bot)) {
                        any = true;
                        let text = team::team_bot_label(bot, copy);
                        list.spawn(button(Action::Select(i), text, TEAM_BOT));
                    }
                }
                if !any {
                    list.spawn(label(
                        "None yet: pick a bot and press Save as team bot.",
                        12.0,
                        DIM,
                    ));
                }
            }
        });
    }
    let in_team = state.team.team().is_some();
    for (entity, show) in [
        (rows.join.single(), !in_team),
        (rows.save.single(), in_team),
    ] {
        if let Some(mut node) = entity.ok().and_then(|e| nodes.get_mut(e).ok()) {
            node.display = if show { Display::Flex } else { Display::None };
        }
    }
    if let (Ok(info), Ok(save_buttons), Ok(conflict), Ok(history)) = (
        rows.info.single(),
        rows.save_buttons.single(),
        rows.conflict.single(),
        rows.history.single(),
    ) {
        team::redraw_team(
            &mut commands,
            &state,
            &library,
            &online,
            &mut nodes,
            info,
            save_buttons,
            conflict,
            history,
        );
    }
    if let Ok(row) = rows.seat_rows.single() {
        commands.entity(row).despawn_children();
        commands.entity(row).with_children(|row| {
            for seat in PlayerId::ALL {
                let bot = &library.bots[library.seats[seat.index()]];
                let shown = &replay.seats[seat.index()];
                row.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|line| {
                    line.spawn(label(
                        format!("{} {:<6}", SEAT_LETTERS[seat.index()], seat.seat()),
                        13.0,
                        DIM,
                    ));
                    if replay.tournament.is_none() {
                        line.spawn((
                            Node {
                                width: px(10),
                                height: px(10),
                                border_radius: BorderRadius::all(px(5)),
                                ..default()
                            },
                            BackgroundColor(color_of(shown.color)),
                        ));
                    }
                    let edited = if bot.edited() { " (edited)" } else { "" };
                    // A tournament game seats the bots in another order, so only a single
                    // match shows who is where.
                    let text = if replay.tournament.is_some() {
                        format!("{}{edited}", bot.name)
                    } else {
                        format!("{}{edited}   now showing: {}", bot.name, shown.name)
                    };
                    line.spawn(label(text, 13.0, Color::WHITE));
                });
            }
        });
    }
    if let Some(Ok((mut text, _))) = rows.help_label.single().ok().map(|e| texts.get_mut(e)) {
        text.0 = match (state.help, state.language) {
            (false, _) => "How to write a bot",
            (true, help::Language::English) => "Back to the code",
            (true, help::Language::French) => "Retour au code",
        }
        .into();
    }
    if let Some(Ok((mut text, mut color))) = rows.status.single().ok().map(|e| texts.get_mut(e)) {
        text.0.clone_from(&state.status);
        color.0 = if state.status_is_error { ERROR } else { DIM };
    }
    if let Some(Ok((mut text, _))) = rows.title.single().ok().map(|e| texts.get_mut(e)) {
        let bot = &library.bots[state.selected];
        text.0 = match &bot.team {
            Some(copy) => {
                let version = copy
                    .base_number
                    .map(|v| format!(" version {v}"))
                    .unwrap_or_default();
                let newer = match (copy.latest > copy.base, &copy.latest_by) {
                    (true, Some(by)) => format!(" - {by} saved a newer one"),
                    (true, None) => " - a newer one is online".to_string(),
                    _ => String::new(),
                };
                format!("Editing team bot {}{version}{newer}", bot.name)
            }
            None => format!("Editing {}.py", bot.name),
        };
    }
}
