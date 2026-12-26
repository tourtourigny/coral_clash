use bevy::prelude::*;
use coral_rules::{Move, PlayerId};

use crate::replay::{Replay, SidePanel, format_time};
use crate::scene::color_of;

const CARD_WIDTH: f32 = 250.0;
const MARGIN: f32 = 14.0;
/// What two players' cards side by side need, with a gap between them.
pub const CARDS_WIDTH: f32 = 2.0 * (CARD_WIDTH + MARGIN) + 12.0;
/// What the top bar needs between the two top cards.
const TOP_BAR_WIDTH: f32 = 280.0;
/// Where the top cards start when the top bar is above them instead.
const BELOW_TOP_BAR: f32 = 78.0;
const MINI_CELL: f32 = 9.0;
const PANEL: Color = Color::srgba(0.02, 0.09, 0.16, 0.78);

/// The panel of one seat, in the corner where that seat starts.
#[derive(Component)]
pub struct SeatPanel(PlayerId);

#[derive(Component)]
pub struct TopBar;

/// A full-width strip of the HUD; it stops short of the side panel.
#[derive(Component)]
pub struct Strip;

#[derive(Component)]
pub struct OutputLine;

#[derive(Component)]
pub struct FinalBoard;

#[derive(Resource)]
pub struct HudState {
    /// The replay and turn the panels show.
    shown: Option<(u64, usize)>,
    /// The final board is open; `S` toggles it.
    pub final_open: bool,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            shown: None,
            final_open: true,
        }
    }
}

fn text(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub fn spawn_hud(mut commands: Commands) {
    for seat in PlayerId::ALL {
        let (top, left) = match seat.index() {
            0 => (true, true),
            1 => (true, false),
            2 => (false, false),
            _ => (false, true),
        };
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: if top { px(MARGIN) } else { Val::Auto },
                bottom: if top { Val::Auto } else { px(MARGIN) },
                left: if left { px(MARGIN) } else { Val::Auto },
                right: if left { Val::Auto } else { px(MARGIN) },
                width: px(CARD_WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(Color::NONE),
            SeatPanel(seat),
        ));
    }

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(14),
                left: px(0),
                right: px(0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Strip,
        ))
        .with_child((
            Node {
                padding: UiRect::axes(px(14), px(8)),
                border_radius: BorderRadius::all(px(8)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PANEL),
            TopBar,
        ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(14),
                left: px(0),
                right: px(0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Strip,
        ))
        .with_child((
            Node {
                max_width: px(560),
                padding: UiRect::axes(px(12), px(6)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(PANEL),
            Visibility::Hidden,
            OutputLine,
            children![text("", 13.0, Color::srgb(0.75, 0.85, 0.9))],
        ));
}

/// Keeps the HUD clear of the side panel: the right-hand seat panels move left of it and the
/// centred strips centre in the space that is left. When that space gets tight, the top cards
/// move below the top bar.
pub fn make_room(
    panel: Res<SidePanel>,
    cameras: Query<&Camera, With<IsDefaultUiCamera>>,
    mut seats: Query<(&SeatPanel, &mut Node), Without<Strip>>,
    mut strips: Query<&mut Node, With<Strip>>,
) {
    let right = px(panel.width);
    let view = cameras.iter().find_map(Camera::logical_target_size);
    let tight = panel.width > 0.0
        && view.is_some_and(|view| view.x - panel.width < CARDS_WIDTH + TOP_BAR_WIDTH);
    let top = px(if tight { BELOW_TOP_BAR } else { MARGIN });
    for (seat, mut node) in &mut seats {
        if matches!(seat.0.index(), 0 | 1) && node.top != top {
            node.top = top;
        }
        if matches!(seat.0.index(), 1 | 2) {
            let wanted = px(panel.width + MARGIN);
            if node.right != wanted {
                node.right = wanted;
            }
        }
    }
    for mut node in &mut strips {
        if node.right != right {
            node.right = right;
        }
    }
}

pub fn toggle_final(keys: Res<ButtonInput<KeyCode>>, mut hud: ResMut<HudState>) {
    if keys.just_pressed(KeyCode::KeyS) {
        hud.final_open = !hud.final_open;
        hud.shown = None;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    mut commands: Commands,
    replay: Res<Replay>,
    panel: Res<SidePanel>,
    mut hud: ResMut<HudState>,
    mut panels: Query<(Entity, &SeatPanel, &mut BorderColor)>,
    top: Query<Entity, With<TopBar>>,
    mut output: Query<(&mut Visibility, &Children), With<OutputLine>>,
    mut texts: Query<&mut Text>,
    finals: Query<Entity, With<FinalBoard>>,
) {
    let state = replay.state();
    for (_, panel, mut border) in &mut panels {
        let active = !state.is_over() && state.current == panel.0 && !replay.at_end();
        let color = color_of(replay.seats[panel.0.index()].color);
        *border = BorderColor::all(if active { color } else { Color::NONE });
    }
    if let Ok(entity) = top.single() {
        commands.entity(entity).despawn_children();
        let mode = if replay.at_end() {
            "game over".to_string()
        } else if replay.playing {
            format!("playing x{}", replay.speed)
        } else {
            "paused".to_string()
        };
        let headline = format!("Turn {} / {}   {mode}", replay.cursor, replay.turns.len());
        let last = match replay.last_turn() {
            Some(turn) => {
                let name = &replay.seats[turn.seat.index()].name;
                match turn.decision.mv {
                    Move::Place(p) => {
                        let piece = &replay.rules.pieces[usize::from(p.piece)];
                        format!("{name} placed {} (+{})", piece.name, piece.size)
                    }
                    Move::Pass => format!("{name} passed"),
                }
            }
            None => "The reef is empty".to_string(),
        };
        commands.entity(entity).with_children(|bar| {
            bar.spawn(text(headline, 17.0, Color::WHITE));
            bar.spawn(text(last, 14.0, Color::srgb(0.7, 0.9, 1.0)));
            if panel.width == 0.0 {
                bar.spawn(text(
                    "Space play/pause   Left/Right step   R restart   1-4 speed   S scores   drag/scroll view   T top",
                    11.0,
                    Color::srgb(0.55, 0.7, 0.8),
                ));
            }
        });
    }

    if hud.shown == Some((replay.id, replay.cursor)) {
        return;
    }
    hud.shown = Some((replay.id, replay.cursor));

    let scores = replay.scores();
    for (entity, panel, _) in &panels {
        let seat = panel.0;
        let shown = &replay.seats[seat.index()];
        let color = color_of(shown.color);
        let remaining = replay.rules.remaining_pieces(state, seat);
        commands.entity(entity).despawn_children();
        commands.entity(entity).with_children(|card| {
            card.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(14),
                        height: px(14),
                        border_radius: BorderRadius::all(px(7)),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
                row.spawn(text(
                    shown.name.clone(),
                    16.0,
                    color.mix(&Color::WHITE, 0.35),
                ));
            });
            card.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|row| {
                row.spawn(text(scores[seat.index()].to_string(), 34.0, Color::WHITE));
                row.spawn(text(
                    format!("points   {} pieces left", remaining.len()),
                    12.0,
                    Color::srgb(0.6, 0.75, 0.85),
                ));
            });
            let times = match replay.turn_times(seat) {
                Some((last, slowest)) => format!(
                    "time {}   slowest {}",
                    format_time(last),
                    format_time(slowest)
                ),
                None => "time -   slowest -".to_string(),
            };
            card.spawn(text(times, 12.0, Color::srgb(0.6, 0.75, 0.85)));
            if let Some(tournament) = &replay.tournament {
                card.spawn(text(
                    format!(
                        "average {:.1} over {} games",
                        tournament.seat_averages[seat.index()],
                        tournament.games
                    ),
                    13.0,
                    Color::srgb(1.0, 0.85, 0.55),
                ));
            }
            card.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(6),
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|pieces| {
                for index in remaining {
                    let cells = &replay.rules.pieces[index].orientations[0];
                    let w = cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
                    let h = cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
                    pieces
                        .spawn(Node {
                            width: px(f32::from(w) * MINI_CELL),
                            height: px(f32::from(h) * MINI_CELL),
                            ..default()
                        })
                        .with_children(|piece| {
                            for &(x, y) in cells {
                                piece.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(f32::from(x) * MINI_CELL),
                                        top: px(f32::from(y) * MINI_CELL),
                                        width: px(MINI_CELL - 1.0),
                                        height: px(MINI_CELL - 1.0),
                                        border_radius: BorderRadius::all(px(2)),
                                        ..default()
                                    },
                                    BackgroundColor(color),
                                ));
                            }
                        });
                }
            });
        });
    }

    if let Ok((mut visibility, children)) = output.single_mut() {
        let lines: Vec<String> = replay
            .last_turn()
            .map(|turn| {
                let name = &replay.seats[turn.seat.index()].name;
                let mut lines: Vec<String> = turn
                    .decision
                    .output
                    .lines()
                    .rev()
                    .take(3)
                    .map(|l| format!("{name}: {l}"))
                    .collect();
                lines.reverse();
                if let Some(error) = &turn.decision.error {
                    lines.push(format!("{name} error: {error}"));
                }
                lines
            })
            .unwrap_or_default();
        visibility.set_if_neq(if lines.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if let Some(mut line) = children.first().and_then(|&c| texts.get_mut(c).ok()) {
            line.0 = lines.join("\n");
        }
    }

    for entity in &finals {
        commands.entity(entity).despawn();
    }
    if replay.at_end() && hud.final_open {
        spawn_final_board(&mut commands, &replay);
    }
}

fn spawn_final_board(commands: &mut Commands, replay: &Replay) {
    let scores = replay.scores();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(5),
            FinalBoard,
            Strip,
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8),
                        padding: UiRect::all(px(20)),
                        min_width: px(380),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.01, 0.06, 0.12, 0.92)),
                ))
                .with_children(|board| {
                    let title = match &replay.tournament {
                        Some(t) => format!("Game {} of the mini tournament", t.game_number),
                        None => "Final reef".to_string(),
                    };
                    board.spawn(text(title, 22.0, Color::WHITE));
                    for (place, seat) in replay.ranking().into_iter().enumerate() {
                        let shown = &replay.seats[seat.index()];
                        ranking_row(
                            board,
                            place + 1,
                            color_of(shown.color),
                            &shown.name,
                            scores[seat.index()].to_string(),
                        );
                    }
                    if let Some(t) = &replay.tournament {
                        board.spawn(text(
                            format!("Averages over {} games (every player order)", t.games),
                            16.0,
                            Color::srgb(0.7, 0.9, 1.0),
                        ));
                        for (place, standing) in t.standings.iter().enumerate() {
                            ranking_row(
                                board,
                                place + 1,
                                color_of(t.colors[standing.entrant]),
                                &t.names[standing.entrant],
                                format!("{:.2}", standing.average),
                            );
                        }
                        board.spawn(text(
                            format!("This game {}.", t.agreement),
                            13.0,
                            Color::srgb(0.6, 0.75, 0.85),
                        ));
                    }
                    board.spawn(text(
                        "S hide   R replay",
                        12.0,
                        Color::srgb(0.5, 0.65, 0.75),
                    ));
                });
        });
}

fn ranking_row(
    board: &mut ChildSpawnerCommands,
    place: usize,
    color: Color,
    name: &str,
    value: String,
) {
    board
        .spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(text(format!("{place}."), 18.0, Color::WHITE));
            row.spawn((
                Node {
                    width: px(14),
                    height: px(14),
                    border_radius: BorderRadius::all(px(7)),
                    ..default()
                },
                BackgroundColor(color),
            ));
            row.spawn((
                Node {
                    min_width: px(200),
                    ..default()
                },
                children![text(name.to_string(), 18.0, color.mix(&Color::WHITE, 0.35))],
            ));
            row.spawn(text(value, 18.0, Color::WHITE));
        });
}
