//! The team part of the bot editor: joining a team with its code, the team's bots, saving with
//! conflict checks, and going back to earlier versions.

use bevy::prelude::*;
use bevy::text::EditableText;
use coral_online::{Error, Team, TeamBot, VersionInfo};

use super::{
    Action, BotLibrary, CodeEditor, DIM, EditorState, LibraryBot, WARNING_TEXT, button, label,
    load_into_editor, remove_bots, save_button, warning_button,
};
use crate::online::{Online, OnlineReply, OnlineRequest};

/// A bot that lives in a team: which one, the version the local copy started from, and the
/// newest version the team has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamCopy {
    pub team_id: String,
    pub bot_id: String,
    pub base: Option<i64>,
    /// The number players see for `base` (1, 2, 3... per bot).
    pub base_number: Option<i64>,
    pub latest: Option<i64>,
    pub latest_by: Option<String>,
    /// An older version loaded from the history: its number and code.
    pub loaded: Option<(i64, String)>,
}

impl TeamCopy {
    fn new(team_id: String, bot_id: String, id: Option<i64>, number: Option<i64>) -> Self {
        Self {
            team_id,
            bot_id,
            base: id,
            base_number: number.or(id),
            latest: id,
            latest_by: None,
            loaded: None,
        }
    }
}

/// Whether `bot` has changes that are in no saved version: edited since the version it follows
/// or since the old version loaded from the history.
pub(super) fn has_unsaved_changes(bot: &LibraryBot) -> bool {
    let from_history = bot
        .team
        .as_ref()
        .and_then(|c| c.loaded.as_ref())
        .is_some_and(|(_, code)| *code == bot.source);
    bot.edited() && !from_history
}

#[derive(Default)]
pub(super) struct TeamState {
    pub teams: Vec<Team>,
    pub current: Option<usize>,
    pub my_name: String,
    /// A save was refused: the bot and the version a teammate saved.
    pub conflict: Option<(String, Option<i64>)>,
    /// The history shown, for this bot (empty while loading).
    pub history: Option<(String, Vec<VersionInfo>)>,
    /// The next refresh replaces this bot's code even if it has local edits.
    pub reload: Option<String>,
    /// A history version waiting for the player to confirm losing unsaved changes.
    pub confirm_load: Option<i64>,
}

impl TeamState {
    pub fn team(&self) -> Option<&Team> {
        self.current.and_then(|i| self.teams.get(i))
    }
}

/// The single-line text boxes of the team section.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputField {
    Code,
    Name,
    BotName,
}

/// What the text boxes held when a button was pressed.
#[derive(Default)]
pub(super) struct InputValues {
    pub code: String,
    pub name: String,
    pub bot_name: String,
}

#[derive(Component)]
pub(super) struct JoinRow;

#[derive(Component)]
pub(super) struct TeamInfo;

#[derive(Component)]
pub(super) struct SaveRow;

#[derive(Component)]
pub(super) struct SaveButtons;

#[derive(Component)]
pub(super) struct ConflictRow;

#[derive(Component)]
pub(super) struct HistoryList;

const INPUT: Color = Color::srgb(0.01, 0.04, 0.08);

pub(super) fn input(field: InputField, width: f32, max: usize, text: &str) -> impl Bundle {
    (
        Node {
            width: px(width),
            padding: UiRect::axes(px(6), px(4)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(INPUT),
        children![(
            bevy::ui_widgets::TextInput,
            EditableText {
                max_characters: Some(max),
                ..EditableText::new(text)
            },
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(Color::WHITE),
            super::cursor_style(),
            Node {
                width: percent(100),
                ..default()
            },
            field,
        )],
    )
}

fn row() -> Node {
    Node {
        column_gap: px(6),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(4),
        ..default()
    }
}

/// The rows above the bot list: join a team, or the team you are in.
pub(super) fn spawn_team_rows(panel: &mut ChildSpawnerCommands) {
    panel.spawn((row(), JoinRow)).with_children(|row| {
        row.spawn(label("Team code", 13.0, DIM));
        row.spawn(input(InputField::Code, 110.0, 40, ""));
        row.spawn(label("Your name", 13.0, DIM));
        row.spawn(input(InputField::Name, 130.0, 40, ""));
        row.spawn(button(Action::Join, "Join team", Color::WHITE));
    });
    panel.spawn((row(), TeamInfo));
}

/// The history of the selected team bot, under the bot list.
pub(super) fn spawn_history(panel: &mut ChildSpawnerCommands) {
    panel.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            display: Display::None,
            ..default()
        },
        HistoryList,
    ));
}

/// The save row and the conflict row, under the code.
pub(super) fn spawn_save_rows(panel: &mut ChildSpawnerCommands) {
    panel.spawn((row(), SaveRow)).with_children(|row| {
        row.spawn((row_node(), SaveButtons));
    });
    panel.spawn((row(), ConflictRow));
}

fn row_node() -> Node {
    Node {
        column_gap: px(6),
        row_gap: px(4),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}

/// Whether the selected bot belongs to the team shown.
fn selected_team_copy<'a>(state: &EditorState, library: &'a BotLibrary) -> Option<&'a TeamCopy> {
    let team = state.team.team()?;
    library.bots[state.selected]
        .team
        .as_ref()
        .filter(|copy| copy.team_id == team.id)
}

/// Handles the team buttons. Returns `false` for actions that are not about the team.
pub(super) fn apply_team(
    action: Action,
    state: &mut EditorState,
    library: &mut BotLibrary,
    online: &mut Online,
    inputs: &InputValues,
) -> bool {
    let team_id = state.team.team().map(|t| t.id.clone());
    match action {
        Action::Join => {
            let code = join_code_in(&inputs.code);
            if code.is_empty() {
                state.error("Type your team's join code first.");
            } else {
                state.team.my_name = inputs.name.trim().to_string();
                online.send(OnlineRequest::Join {
                    code: code.to_string(),
                    name: state.team.my_name.clone(),
                });
                state.info("Joining the team...");
            }
        }
        Action::Leave => {
            if let Some(team) = team_id {
                online.send(OnlineRequest::Leave { team });
            }
        }
        Action::Refresh => online.send(OnlineRequest::Teams),
        Action::SwitchTeam(i) => {
            state.team.current = Some(i);
            state.team.history = None;
            state.team.conflict = None;
            if let Some(team) = state.team.team() {
                online.send(OnlineRequest::Bots {
                    team: team.id.clone(),
                });
            }
        }
        Action::SaveTeam => {
            let Some(team) = team_id else {
                return true;
            };
            let bot = &library.bots[state.selected];
            match selected_team_copy(state, library) {
                Some(copy) => {
                    online.send(OnlineRequest::Save {
                        bot: copy.bot_id.clone(),
                        base: copy.base,
                        code: bot.source.clone(),
                        note: None,
                    });
                    state.info("Saving...");
                }
                None => {
                    online.send(OnlineRequest::Create {
                        team,
                        name: bot.name.clone(),
                        code: bot.source.clone(),
                    });
                    state.info(format!("Saving {} as a team bot...", bot.name));
                }
            }
        }
        Action::History => {
            if let Some(copy) = selected_team_copy(state, library) {
                let bot = copy.bot_id.clone();
                online.send(OnlineRequest::History { bot: bot.clone() });
                state.team.history = Some((bot, Vec::new()));
            }
        }
        Action::CloseHistory => state.team.history = None,
        Action::LoadVersion(version) => {
            let Some((bot_id, _)) = &state.team.history else {
                return true;
            };
            let unsaved = find_team_bot(library, bot_id)
                .is_some_and(|i| has_unsaved_changes(&library.bots[i]));
            if unsaved {
                state.team.confirm_load = Some(version);
            } else {
                state.team.confirm_load = None;
                online.send(OnlineRequest::Version {
                    bot: bot_id.clone(),
                    version,
                });
            }
        }
        Action::ConfirmLoad => {
            if let (Some(version), Some((bot, _))) =
                (state.team.confirm_load.take(), &state.team.history)
            {
                online.send(OnlineRequest::Version {
                    bot: bot.clone(),
                    version,
                });
            }
        }
        Action::CancelLoad => state.team.confirm_load = None,
        Action::LoadTheirs => {
            if let (Some((bot, _)), Some(team)) = (state.team.conflict.take(), team_id) {
                state.team.reload = Some(bot);
                online.send(OnlineRequest::Bots { team });
            }
        }
        Action::Overwrite => {
            if let Some((bot_id, latest)) = state.team.conflict.take() {
                let code = library
                    .bots
                    .iter()
                    .find(|b| b.team.as_ref().is_some_and(|c| c.bot_id == bot_id))
                    .map(|b| b.source.clone())
                    .unwrap_or_default();
                online.send(OnlineRequest::Save {
                    bot: bot_id,
                    base: latest,
                    code,
                    note: Some("overwrote a teammate's version".into()),
                });
                state.info("Saving over your teammate's version...");
            }
        }
        _ => return false,
    }
    true
}

/// The join code in what was typed or pasted: the one word with eight letters and digits
/// (`K7MP-2QXA`), so "Code: K7MP-2QXA" works too, or else everything typed.
fn join_code_in(typed: &str) -> &str {
    let codes: Vec<&str> = typed
        .split(|c: char| c.is_whitespace() || c == ':' || c == ',')
        .filter(|w| w.chars().filter(char::is_ascii_alphanumeric).count() == 8)
        .collect();
    match codes[..] {
        [only] => only,
        _ => typed.trim(),
    }
}

fn find_team_bot(library: &BotLibrary, bot_id: &str) -> Option<usize> {
    library
        .bots
        .iter()
        .position(|b| b.team.as_ref().is_some_and(|c| c.bot_id == bot_id))
}

/// Brings the team's bots into the library. Local copies without edits follow the team's latest
/// version; edited ones keep their edits and the version they started from.
fn merge_team_bots(
    state: &mut EditorState,
    library: &mut BotLibrary,
    team: &str,
    bots: Vec<TeamBot>,
) {
    let reload = state.team.reload.take();
    for remote in bots {
        let code = remote.code.unwrap_or_default();
        match find_team_bot(library, &remote.bot_id) {
            Some(i) => {
                let bot = &mut library.bots[i];
                let follow = !bot.edited() || reload.as_deref() == Some(remote.bot_id.as_str());
                bot.name = remote.name;
                let copy = bot.team.as_mut().expect("team bot");
                copy.latest = remote.version_id;
                copy.latest_by = remote.saved_by_name;
                if follow {
                    copy.base = remote.version_id;
                    copy.base_number = remote.version_number.or(remote.version_id);
                    copy.loaded = None;
                    bot.original.clone_from(&code);
                    bot.source = code;
                }
            }
            None => library.bots.push(LibraryBot {
                name: remote.name,
                original: code.clone(),
                source: code,
                team: Some(TeamCopy {
                    latest_by: remote.saved_by_name,
                    ..TeamCopy::new(
                        team.to_string(),
                        remote.bot_id,
                        remote.version_id,
                        remote.version_number,
                    )
                }),
            }),
        }
    }
}

/// Reads the online replies into the editor.
pub(super) fn handle_replies(
    mut state: ResMut<EditorState>,
    mut library: ResMut<BotLibrary>,
    mut online: ResMut<Online>,
    mut editors: Query<&mut EditableText, With<CodeEditor>>,
) {
    while let Some(reply) = online.next_reply() {
        state.dirty = true;
        let shown_before = library.bots[state.selected].source.clone();
        handle_reply(reply, &mut state, &mut library, &mut online);
        if library.bots[state.selected].source != shown_before {
            load_into_editor(&library.bots[state.selected].source, &mut editors);
        }
    }
}

fn handle_reply(
    reply: OnlineReply,
    state: &mut EditorState,
    library: &mut BotLibrary,
    online: &mut Online,
) {
    match reply {
        OnlineReply::Teams(Ok(teams)) => {
            let current = state.team.team().map(|t| t.id.clone());
            state.team.current = current
                .and_then(|id| teams.iter().position(|t| t.id == id))
                .or((!teams.is_empty()).then_some(0));
            state.team.teams = teams;
            if let Some(team) = state.team.team() {
                online.send(OnlineRequest::Bots {
                    team: team.id.clone(),
                });
            }
        }
        OnlineReply::Joined(Ok(team)) => {
            state.info(format!("You joined {}.", team.name));
            online.send(OnlineRequest::Teams);
        }
        OnlineReply::Left {
            team,
            result: Ok(()),
        } => {
            let name = state
                .team
                .teams
                .iter()
                .find(|t| t.id == team)
                .map(|t| t.name.clone())
                .unwrap_or_default();
            remove_bots(state, library, |b| {
                b.team.as_ref().is_none_or(|c| c.team_id != team)
            });
            state.team.teams.retain(|t| t.id != team);
            state.team.current = (!state.team.teams.is_empty()).then_some(0);
            state.team.history = None;
            state.team.conflict = None;
            state.info(format!("You left {name}."));
        }
        OnlineReply::Bots {
            team,
            result: Ok(bots),
        } => merge_team_bots(state, library, &team, bots),
        OnlineReply::Created {
            team,
            name,
            code,
            result: Ok(created),
        } => {
            let from = state.selected;
            library.bots.push(LibraryBot {
                name: name.clone(),
                original: code.clone(),
                source: code,
                team: Some(TeamCopy {
                    latest_by: Some(state.team.my_name.clone()),
                    ..TeamCopy::new(
                        team.clone(),
                        created.bot_id,
                        Some(created.version_id),
                        created.version_number,
                    )
                }),
            });
            let original = library.bots[from].original.clone();
            library.bots[from].source = original;
            state.select(library.bots.len() - 1, library);
            for seat in &mut library.seats {
                if *seat == from {
                    *seat = state.selected;
                }
            }
            state.info(format!("Saved {name} for your team."));
            online.send(OnlineRequest::Bots { team });
        }
        OnlineReply::Saved {
            bot,
            code,
            result: Ok(saved),
        } => {
            if let Some(i) = find_team_bot(library, &bot) {
                let entry = &mut library.bots[i];
                entry.original = code;
                let copy = entry.team.as_mut().expect("team bot");
                copy.base = Some(saved.version_id);
                copy.base_number = saved.version_number.or(Some(saved.version_id));
                copy.latest = Some(saved.version_id);
                copy.latest_by = Some(state.team.my_name.clone());
                copy.loaded = None;
            }
            state.team.conflict = None;
            let number = saved.version_number.unwrap_or(saved.version_id);
            state.info(format!("Saved as version {number}."));
            if let Some(team) = state.team.team() {
                online.send(OnlineRequest::Bots {
                    team: team.id.clone(),
                });
            }
        }
        OnlineReply::Saved {
            bot,
            result: Err(Error::Conflict { latest }),
            ..
        } => {
            let by = find_team_bot(library, &bot)
                .and_then(|i| library.bots[i].team.as_ref()?.latest_by.clone())
                .unwrap_or_else(|| "A teammate".into());
            state.team.conflict = Some((bot, latest));
            state.error(format!(
                "Not saved: {by} saved a newer version while you edited. Load theirs, or overwrite it with yours."
            ));
            if let Some(team) = state.team.team() {
                online.send(OnlineRequest::Bots {
                    team: team.id.clone(),
                });
            }
        }
        OnlineReply::History {
            bot,
            result: Ok(versions),
        } => {
            if state.team.history.as_ref().is_some_and(|(b, _)| *b == bot) {
                state.team.history = Some((bot, versions));
            }
        }
        OnlineReply::Version {
            bot,
            version,
            result: Ok(code),
        } => {
            if let Some(i) = find_team_bot(library, &bot) {
                let number = state
                    .team
                    .history
                    .as_ref()
                    .and_then(|(_, versions)| versions.iter().find(|v| v.version_id == version))
                    .and_then(|v| v.version_number)
                    .unwrap_or(version);
                let entry = &mut library.bots[i];
                entry.source.clone_from(&code);
                if let Some(copy) = entry.team.as_mut() {
                    copy.loaded = (entry.source != entry.original).then_some((number, code));
                }
                state.select(i, library);
                state.info(format!(
                    "Version {number} is in the editor. Save to team to make it the latest version."
                ));
            }
        }
        OnlineReply::Renamed {
            bot,
            name,
            result: Ok(()),
        } => {
            if let Some(i) = find_team_bot(library, &bot) {
                let old = std::mem::replace(&mut library.bots[i].name, name.clone());
                if i == state.selected {
                    state.name_box = Some(name.clone());
                }
                state.info(format!("Renamed {old} to {name} for your team."));
            }
        }
        OnlineReply::Teams(Err(e))
        | OnlineReply::Joined(Err(e))
        | OnlineReply::Left { result: Err(e), .. }
        | OnlineReply::Bots { result: Err(e), .. }
        | OnlineReply::Created { result: Err(e), .. }
        | OnlineReply::Saved { result: Err(e), .. }
        | OnlineReply::History { result: Err(e), .. }
        | OnlineReply::Version { result: Err(e), .. }
        | OnlineReply::Renamed { result: Err(e), .. } => {
            let hint = match e {
                Error::NameTaken => " Type another name in the Bot name box.",
                _ => "",
            };
            state.error(format!("{e}.{hint}"));
        }
    }
}

/// The label a team bot gets in the bot list.
pub(super) fn team_bot_label(bot: &LibraryBot, copy: &TeamCopy) -> String {
    let from_history = copy.loaded.as_ref().filter(|_| bot.edited());
    let number = from_history.map(|(n, _)| *n).or(copy.base_number);
    let mut text = match number {
        Some(v) => format!("{} v{v}", bot.name),
        None => bot.name.clone(),
    };
    if bot.edited() {
        text.push_str(" *");
    }
    if from_history.is_some() {
        text.push_str(" (from history)");
    }
    if copy.latest > copy.base {
        text.push_str(" (newer online)");
    }
    text
}

/// Redraws the team rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn redraw_team(
    commands: &mut Commands,
    state: &EditorState,
    library: &BotLibrary,
    online: &Online,
    nodes: &mut Query<&mut Node, TeamNodes>,
    info: Entity,
    save_buttons: Entity,
    conflict: Entity,
    history: Entity,
) {
    let team = state.team.team();
    let shown = |on: bool| if on { Display::Flex } else { Display::None };
    for (entity, display) in [
        (info, shown(team.is_some())),
        (
            conflict,
            shown(state.team.conflict.is_some() || state.team.confirm_load.is_some()),
        ),
        (history, shown(state.team.history.is_some())),
    ] {
        if let Ok(mut node) = nodes.get_mut(entity) {
            node.display = display;
        }
    }

    commands.entity(info).despawn_children();
    if let Some(team) = team {
        let syncing = if online.in_flight > 0 {
            "   syncing..."
        } else {
            ""
        };
        let you = if state.team.my_name.is_empty() {
            String::new()
        } else {
            format!(" - you are {}", state.team.my_name)
        };
        let teams = state.team.teams.clone();
        let current = state.team.current;
        let title = format!("Team {}{you}{syncing}", team.name);
        commands.entity(info).with_children(|row| {
            row.spawn(label(title, 14.0, Color::WHITE));
            row.spawn(button(Action::Refresh, "Refresh", Color::WHITE));
            row.spawn(button(Action::Leave, "Leave", Color::WHITE));
            if teams.len() > 1 {
                for (i, other) in teams.iter().enumerate() {
                    if Some(i) != current {
                        row.spawn(button(
                            Action::SwitchTeam(i),
                            format!("Switch to {}", other.name),
                            DIM,
                        ));
                    }
                }
            }
        });
    }

    let copy = selected_team_copy(state, library);
    commands.entity(save_buttons).despawn_children();
    if team.is_some() {
        let save = if copy.is_some() {
            "Save to team"
        } else {
            "Save as team bot"
        };
        let has_copy = copy.is_some();
        commands.entity(save_buttons).with_children(|row| {
            row.spawn(save_button(Action::SaveTeam, save));
            if has_copy {
                row.spawn(button(Action::History, "History", Color::WHITE));
            }
        });
    }

    commands.entity(conflict).despawn_children();
    if state.team.conflict.is_some() {
        commands.entity(conflict).with_children(|row| {
            row.spawn(button(Action::LoadTheirs, "Load theirs", Color::WHITE));
            row.spawn(warning_button(Action::Overwrite, "Overwrite with mine"));
            row.spawn(label(
                "Overwrite makes your code the latest; theirs stays in History.",
                12.0,
                DIM,
            ));
        });
    } else if let Some(version) = state.team.confirm_load {
        let number = state
            .team
            .history
            .as_ref()
            .and_then(|(_, versions)| versions.iter().find(|v| v.version_id == version))
            .and_then(|v| v.version_number)
            .unwrap_or(version);
        commands.entity(conflict).with_children(|row| {
            row.spawn(label(
                format!("You have unsaved changes. Load v{number} and lose them?"),
                13.0,
                WARNING_TEXT,
            ));
            row.spawn(warning_button(
                Action::ConfirmLoad,
                format!("Load v{number} anyway"),
            ));
            row.spawn(button(Action::CancelLoad, "Cancel", Color::WHITE));
        });
    }

    commands.entity(history).despawn_children();
    if let Some((_, versions)) = &state.team.history {
        let versions = versions.clone();
        commands.entity(history).with_children(|list| {
            list.spawn(row_node()).with_children(|row| {
                let title = if versions.is_empty() {
                    "History (loading...)"
                } else {
                    "History - click a version to load it"
                };
                row.spawn(label(title, 12.0, DIM));
                row.spawn(button(Action::CloseHistory, "Close", Color::WHITE));
            });
            for version in versions.iter().take(8) {
                let time = version
                    .saved_at
                    .get(..16)
                    .unwrap_or(&version.saved_at)
                    .replace('T', " ");
                let note = version
                    .note
                    .as_deref()
                    .map(|n| format!(" - {n}"))
                    .unwrap_or_default();
                let number = version.version_number.unwrap_or(version.version_id);
                list.spawn(button(
                    Action::LoadVersion(version.version_id),
                    format!("v{number}  {}  {time}{note}", version.saved_by_name),
                    Color::WHITE,
                ));
            }
        });
    }
}

/// The team rows whose display the redraw switches.
pub(super) type TeamNodes = Or<(
    With<JoinRow>,
    With<TeamInfo>,
    With<SaveRow>,
    With<ConflictRow>,
    With<HistoryList>,
)>;
