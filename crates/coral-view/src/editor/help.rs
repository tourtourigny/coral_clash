//! The help pages of the bot editor: how a bot works, ways to build one, and every function and
//! value a bot can use.

use bevy::prelude::*;

use super::scroll;

const HEADING: Color = Color::srgb(1.0, 0.85, 0.55);
const BODY: Color = Color::srgb(0.82, 0.9, 0.95);
const CODE: Color = Color::srgb(0.65, 0.95, 0.75);
const CODE_BACKGROUND: Color = Color::srgb(0.01, 0.04, 0.08);
const NAME: Color = Color::srgb(0.6, 0.85, 1.0);

/// The help pages, in order.
enum Block {
    Heading(&'static str),
    Paragraph(&'static str),
    Code(&'static str),
    /// A function or value: its signature, then what it does.
    Item(&'static str, &'static str),
}

use Block::{Code, Heading, Item, Paragraph};

const PAGES: &[Block] = &[
    Heading("How a bot works"),
    Paragraph(
        "A bot is one Python file. It sets NAME and COLOR (shown beside the reef) and defines \
         decide(state). On each of its turns the game calls decide with the current state, and the \
         bot returns one of legal_moves(state). decide is only called when the bot has at least one \
         legal move.",
    ),
    Code(
        "import random\n\nNAME = \"Reef Raider\"\nCOLOR = \"#ff7f50\"\n\n\
         def decide(state):\n    moves = legal_moves(state)\n    return random.choice(moves)",
    ),
    Paragraph(
        "Seats are numbered 0 to 3 (north, east, south, west). Every piece must touch your own \
         coral only corner to corner, never along an edge; touching other players' coral is fine. \
         You score 1 point per cell your coral covers, plus PEARL_POINTS for each pearl.",
    ),
    Heading("Ways to build a bot"),
    Item(
        "1. Random",
        "Pick any legal move: random.choice(legal_moves(state)). This is the Drifter.",
    ),
    Item(
        "2. Greedy",
        "Score every move now and keep the best: the biggest piece (m.size, the Brute) or the \
         most points including pearls (m.points, the Pearl Diver). Break ties with random.choice.",
    ),
    Code(
        "def decide(state):\n    moves = legal_moves(state)\n    best = max([m.points for m in moves])\n    \
         return random.choice([m for m in moves if m.points == best])",
    ),
    Item(
        "3. Look ahead",
        "Try a move with apply(state, m) and judge the state it leaves: how much room you keep \
         (len(growth_cells(after, state.me))), how much you take from others, which of your \
         pieces still fit (placeable_pieces). apply is fast, so you can try every move.",
    ),
    Code(
        "def decide(state):\n    def room(m):\n        after = apply(state, m)\n        \
         return m.points * 3 + len(growth_cells(after, state.me))\n    \
         return max(legal_moves(state), key=room)",
    ),
    Item(
        "4. Simulate",
        "For a few promising moves, play the rest of the game many times with playout(after) and \
         keep the move with the best average final score (Monte Carlo).",
    ),
    Code(
        "def decide(state):\n    moves = sorted(legal_moves(state), key=lambda m: -m.points)[:6]\n    \
         def average(m):\n        after = apply(state, m)\n        \
         return sum(playout(after)[state.me] for _ in range(20)) / 20\n    \
         return max(moves, key=average)",
    ),
    Heading("Functions"),
    Item(
        "legal_moves(state, seat=None)",
        "Every legal move for seat, by default the player whose turn it is. A list of Move.",
    ),
    Item(
        "apply(state, move)",
        "A new state with move (or PASS) played by the player whose turn it is. state itself is \
         unchanged, so you can try many moves.",
    ),
    Item(
        "scores(state)",
        "Every seat's score in state, as a list indexed by seat: cells covered plus pearls.",
    ),
    Item(
        "board(state)",
        "The reef as rows: board(state)[y][x] is a seat (0-3), None for an empty cell, -1 off \
         the reef, -2 for a rock.",
    ),
    Item(
        "growth_cells(state, seat=None)",
        "Empty cells (x, y) where seat's coral can grow next: every legal move covers one. A good \
         measure of how much room a seat has left.",
    ),
    Item(
        "placeable_pieces(state, seat=None)",
        "Names of seat's remaining pieces that still fit somewhere on the reef.",
    ),
    Item(
        "playout(state, policy=\"biggest\")",
        "Plays the rest of the game quickly and returns every seat's final score. Players place a \
         random legal piece (\"random\") or a random one of their biggest pieces that fit \
         (\"biggest\"). Each call is a different game; up to 3000 calls per turn.",
    ),
    Heading("Values"),
    Item(
        "state",
        "me (your seat), turn (whose turn it is in this state), turn_number, over, players, \
         memory.",
    ),
    Item(
        "state.players[seat]",
        "seat, name, color, score, remaining (names of the pieces not placed yet).",
    ),
    Item(
        "state.memory",
        "A dict your bot keeps from one turn to the next, for plans or notes.",
    ),
    Item(
        "Move",
        "piece (name), orientation, x, y, size (cells), points (cells plus pearls covered), cells \
         (list of (x, y)).",
    ),
    Item(
        "PIECES",
        "Every piece by name: name, size, orientations, cells.",
    ),
    Item(
        "ROCKS, PEARLS, PEARL_POINTS",
        "Cells (x, y) nobody can cover; cells worth PEARL_POINTS extra to whoever covers them.",
    ),
    Item(
        "PASS",
        "Return it to skip a turn (only useful in rare cases).",
    ),
    Heading("Limits"),
    Paragraph(
        "Each turn may take up to 1 second. Bots run sandboxed: no files, network or clock. \
         random is seeded per game, so a game replays exactly. A bot that raises an error or \
         returns an illegal move passes that turn, and the error appears under the editor. Use \
         print() to see values: the last lines show below the reef.",
    ),
];

#[derive(Component)]
pub(super) struct HelpPane;

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// The help pages with their scroll bar, hidden until opened.
pub(super) fn spawn_help(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                border_radius: BorderRadius::all(px(6)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(CODE_BACKGROUND),
            HelpPane,
        ))
        .with_children(|pane| {
            let pages = pane
                .spawn((
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        padding: UiRect {
                            left: px(10),
                            right: px(18),
                            top: px(10),
                            bottom: px(10),
                        },
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .observe(scroll::on_wheel)
                .with_children(|pages| {
                    for block in PAGES {
                        match block {
                            Heading(title) => {
                                pages.spawn((
                                    Node {
                                        margin: UiRect::top(px(8)),
                                        ..default()
                                    },
                                    children![text(title, 16.0, HEADING)],
                                ));
                            }
                            Paragraph(body) => {
                                pages.spawn(text(body, 13.0, BODY));
                            }
                            Code(code) => {
                                pages.spawn((
                                    Node {
                                        padding: UiRect::all(px(8)),
                                        border_radius: BorderRadius::all(px(4)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.04, 0.1, 0.16)),
                                    children![text(code, 12.0, CODE)],
                                ));
                            }
                            Item(name, body) => {
                                pages.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(2),
                                        ..default()
                                    },
                                    children![text(name, 13.0, NAME), text(body, 13.0, BODY)],
                                ));
                            }
                        }
                    }
                })
                .id();
            pane.spawn(scroll::scroll_bar(pages)).with_children(|bar| {
                bar.spawn(scroll::thumb()).observe(scroll::on_thumb_drag);
            });
        });
}
