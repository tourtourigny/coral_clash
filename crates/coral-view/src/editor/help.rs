//! The bot guide of the editor ("How to write a bot"): a first bot, the rules, the pieces, moves,
//! the board, debugging with print, ways to build a better bot, the example bots, and every
//! function and value.
//! The example outputs are what the game really prints.

use bevy::prelude::*;
use coral_rules::standard_pieces;

use super::scroll;

const HEADING: Color = Color::srgb(1.0, 0.85, 0.55);
const BODY: Color = Color::srgb(0.82, 0.9, 0.95);
const CODE: Color = Color::srgb(0.65, 0.95, 0.75);
const CODE_BACKGROUND: Color = Color::srgb(0.01, 0.04, 0.08);
const BLOCK_BACKGROUND: Color = Color::srgb(0.04, 0.1, 0.16);
const OUTPUT: Color = Color::srgb(0.92, 0.95, 0.97);
const OUTPUT_BORDER: Color = Color::srgb(0.3, 0.62, 0.68);
const NAME: Color = Color::srgb(0.6, 0.85, 1.0);
const RETURNS: Color = Color::srgb(0.98, 0.8, 0.45);
const PIECE: Color = Color::srgb(1.0, 0.5, 0.38);
const DIM: Color = Color::srgb(0.55, 0.7, 0.8);

enum Block {
    Heading(&'static str),
    Paragraph(&'static str),
    Code(&'static str),
    /// What the code above prints, as the console shows it.
    Output(&'static str),
    /// A function or value: how to write it, what it gives back, then what it does.
    Item(&'static str, &'static str, &'static str),
    /// Every piece, drawn.
    Pieces,
}

use Block::{Code, Heading, Item, Output, Paragraph, Pieces};

const PAGES: &[Block] = &[
    Heading("Your first bot"),
    Paragraph(
        "A bot is a small Python program. On each of your turns, the game calls your function \
         decide(state). It looks at the game and returns the move it wants to play: one of the \
         moves in legal_moves(state).",
    ),
    Code(
        "import random\n\n\
         NAME = \"Reef Raider\"     # the name shown beside the reef\n\
         COLOR = \"#ff7f50\"        # the colour of your coral\n\n\
         def decide(state):\n    \
         moves = legal_moves(state)    # every move you can play now\n    \
         return random.choice(moves)   # pick one at random",
    ),
    Paragraph(
        "To try it: change the code, press a player button (N, E, S or W) to choose who plays \
         it, then press Play match.",
    ),
    Heading("The rules in short"),
    Paragraph(
        "- 4 players: North, East, South and West, numbered 0, 1, 2 and 3. They play in that \
         order.\n\
         - Everyone has the same 11 pieces of coral. On your turn you place one piece, turned or \
         flipped any way you like.\n\
         - Your first piece must cover your start cell, near your corner of the reef.\n\
         - Every next piece must touch your own coral corner to corner, and never side by side. \
         Touching other players' coral is allowed.\n\
         - Nobody can cover a rock. A pearl gives 3 extra points to whoever covers it.\n\
         - The game ends when nobody can place a piece.\n\
         - Score: 1 point per cell your coral covers, plus 3 per pearl. Most points wins.",
    ),
    Heading("The pieces"),
    Pieces,
    Paragraph(
        "Big pieces score more but get harder to fit as the reef fills up, so good bots often \
         place them first.",
    ),
    Heading("Moves"),
    Paragraph(
        "legal_moves(state) gives a list of moves. A move is one piece, turned one way, at one \
         place. So the same piece shows up many times: once for each way it fits.",
    ),
    Code(
        "moves = legal_moves(state)\nm = moves[0]\n\
         print(len(moves), m.piece, m.size, m.points, m.cells)",
    ),
    Output("45 polyp 1 1 [(2, 2)]"),
    Paragraph(
        "That is North's first turn: 45 moves, and they all cover the start cell (2, 2). Later, \
         a move can cover a pearl:",
    ),
    Code("print(m.piece, m.size, m.points, m.cells)"),
    Output("staghorn 4 7 [(3, 5), (4, 5), (5, 5), (6, 5)]"),
    Paragraph(
        "This staghorn covers 4 cells and one pearl, so it scores 4 + 3 = 7 points. A cell is \
         (x, y): x counts columns from the left, y counts rows from the top, both from 0.",
    ),
    Item("m.piece", "text", "The piece's name, like \"star\"."),
    Item("m.cells", "list of (x, y)", "The cells the move covers."),
    Item("m.size", "number", "How many cells it covers."),
    Item(
        "m.points",
        "number",
        "The points it scores: its size plus 3 for each pearl it covers.",
    ),
    Item(
        "m.x, m.y, m.orientation",
        "numbers",
        "Where the piece goes (the top-left corner of its box) and how it is turned.",
    ),
    Heading("The board"),
    Paragraph(
        "board(state) gives the reef as a list of rows, so board(state)[y][x] tells you what is \
         on cell (x, y):",
    ),
    Item(
        "0, 1, 2, 3",
        "",
        "Coral of that player (0 North, 1 East, 2 South, 3 West).",
    ),
    Item("None", "", "Empty water: coral can grow here."),
    Item("-1", "", "Outside the round reef."),
    Item("-2", "", "A rock: nobody can cover it."),
    Item(
        "-3",
        "",
        "A pearl nobody has covered yet: +3 points for whoever does.",
    ),
    Code("grid = board(state)\nprint(grid[7])"),
    Output("[None, -2, -2, None, -3, None, -2, -2, -2, None, -3, None, -2, -2, None]"),
    Paragraph("Row 7 crosses the middle of the reef: rocks, pearls and empty water."),
    Heading("Find out what your bot is thinking"),
    Paragraph(
        "1. Add print(...) inside decide.\n\
         2. Press Play match.\n\
         3. Press Space to pause, then the Left and Right arrow keys to go back or forward one \
         turn. If the keys do nothing, click the reef first.\n\
         4. Read the Console under the code. It shows everything printed on the turn you see on \
         the reef. Select the text to copy it, or press Copy.",
    ),
    Code(
        "def decide(state):\n    moves = legal_moves(state)\n    \
         best = max([m.points for m in moves])\n    \
         print(\"turn\", state.turn_number, \"moves:\", len(moves), \"best:\", best)\n    \
         return random.choice([m for m in moves if m.points == best])",
    ),
    Output("Turn 1 of 48 - Reef Raider (player N):\nturn 0 moves: 45 best: 5"),
    Paragraph(
        "(The number of turns depends on the game.) When your code has a mistake, the Console \
         turns red and tells you the line:",
    ),
    Output("Error: line 4: TypeError: object of type 'int' has no len()"),
    Paragraph(
        "That turn counts as a pass. Fix line 4 and press Play match again. If the code can't \
         run at all, the match doesn't start and the Console says why.",
    ),
    Heading("Ways to build a better bot"),
    Item(
        "1. Random",
        "",
        "Pick any legal move: random.choice(legal_moves(state)). This is the Drifter.",
    ),
    Item(
        "2. Greedy",
        "",
        "Give every move a score now and keep the best: the biggest piece (m.size, the Brute) or \
         the most points with pearls (m.points, the Pearl Diver).",
    ),
    Code(
        "def decide(state):\n    moves = legal_moves(state)\n    \
         best = max([m.points for m in moves])\n    \
         return random.choice([m for m in moves if m.points == best])",
    ),
    Item(
        "3. Look ahead",
        "",
        "Try a move with apply(state, m) and look at the game it leaves: how much room you keep \
         to grow (growth_cells), how much room the others lose, which of your pieces still fit \
         (placeable_pieces). apply is fast, so you can try every move. The Grower and the \
         Blocker work like this.",
    ),
    Code(
        "def decide(state):\n    def value(m):\n        after = apply(state, m)\n        \
         room = len(growth_cells(after, state.me))\n        \
         return m.points * 3 + room\n    \
         return max(legal_moves(state), key=value)",
    ),
    Item(
        "4. Simulate",
        "",
        "For a few good moves, play the rest of the game many times with playout and keep the \
         move with the best average final score. This is the Monte Carlo bot.",
    ),
    Code(
        "def decide(state):\n    moves = sorted(legal_moves(state), key=lambda m: -m.points)[:6]\n    \
         def average(m):\n        after = apply(state, m)\n        \
         return sum([playout(after)[state.me] for _ in range(20)]) / 20\n    \
         return max(moves, key=average)",
    ),
    Heading("Example bots"),
    Paragraph(
        "Six example bots come with the game: Drifter, Brute, Pearl Diver, Grower, Blocker and \
         Monte Carlo. Their code, with explanations, is in the bots folder of the game's Files: \
         on the game's Arcade page, press Files just above the description. Copy anything you \
         like into your own bot, then try them against each other to find the best one to \
         start from. The Drifter, Brute and Pearl Diver are in the bot list: they are the bots \
         your team has to beat.",
    ),
    Heading("Functions"),
    Paragraph(
        "player is a player number (0-3). Leave it out to mean the player whose turn it is: you.",
    ),
    Item(
        "legal_moves(state, player=None)",
        "list of moves",
        "Every move the player can play now.\nlen(legal_moves(state))  ->  45",
    ),
    Item(
        "apply(state, move)",
        "a new state",
        "The game as it would be after the move. The real game does not change, so you can try \
         as many moves as you like.\nscores(apply(state, m))  ->  [1, 0, 0, 0]",
    ),
    Item(
        "scores(state)",
        "list of 4 numbers",
        "Every player's points, in player order.\nscores(state)  ->  [5, 4, 5, 5]",
    ),
    Item(
        "board(state)",
        "list of rows",
        "What is on every cell: see The board above.\nboard(state)[0][0]  ->  -1",
    ),
    Item(
        "growth_cells(state, player=None)",
        "list of (x, y)",
        "Empty cells where the player's coral can grow next. More cells means more room.\n\
         len(growth_cells(state))  ->  3",
    ),
    Item(
        "placeable_pieces(state, player=None)",
        "list of names",
        "The player's pieces that still fit somewhere.\n\
         placeable_pieces(state)  ->  ['polyp', 'bud', 'rod', ...]",
    ),
    Item(
        "playout(state, policy=\"biggest\")",
        "list of 4 numbers",
        "Plays the rest of the game quickly at random and gives the final scores. Each call \
         plays a different game; you can call it up to 3000 times per turn. With \
         policy=\"random\" the players pick any move instead of a big one.\n\
         playout(state)  ->  [43, 34, 29, 34]",
    ),
    Heading("Values"),
    Item("state.me", "number", "Your player number (0-3)."),
    Item(
        "state.turn_number",
        "number",
        "How many turns everyone has played before this one. North's first turn is 0, North's \
         second turn is 4.",
    ),
    Item(
        "state.players",
        "list of 4 players",
        "Each player has player (its number), name, color, score and remaining (the names of \
         the pieces it has not placed yet).\n\
         state.players[0].remaining  ->  ['polyp', 'bud', 'rod', ...]",
    ),
    Item(
        "state.memory",
        "dict",
        "A dictionary your bot keeps from one turn to the next, for plans or notes.",
    ),
    Item(
        "PIECES",
        "dict",
        "Every piece by name, with its size, orientations (how many ways it can be turned) and \
         cells.\nPIECES[\"elbow\"].size  ->  3",
    ),
    Item(
        "ROCKS, PEARLS",
        "lists of (x, y)",
        "Where the rocks and pearls are.\nPEARLS[0]  ->  (4, 7)",
    ),
    Item("PEARL_POINTS", "number", "The bonus for a pearl: 3."),
    Item("PASS", "", "Return it to skip your turn. Rarely useful."),
    Heading("Limits"),
    Paragraph(
        "Each turn may take up to 1 second. Bots can't use files, the internet or the clock. \
         random gives the same numbers when a game is replayed. A bot that crashes or returns \
         something that is not a legal move passes that turn.",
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

/// Every piece as small squares, with its name and size.
fn spawn_pieces(pages: &mut ChildSpawnerCommands) {
    const CELL: f32 = 11.0;
    pages
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(14),
            row_gap: px(10),
            ..default()
        })
        .with_children(|gallery| {
            for piece in standard_pieces() {
                let width = piece.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
                let height = piece.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
                gallery
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        min_width: px(58),
                        ..default()
                    })
                    .with_children(|card| {
                        card.spawn(Node {
                            width: px(f32::from(width) * CELL),
                            height: px(f32::from(height) * CELL),
                            ..default()
                        })
                        .with_children(|shape| {
                            for &(x, y) in &piece.cells {
                                shape.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(f32::from(x) * CELL),
                                        top: px(f32::from(y) * CELL),
                                        width: px(CELL - 1.0),
                                        height: px(CELL - 1.0),
                                        border_radius: BorderRadius::all(px(2)),
                                        ..default()
                                    },
                                    BackgroundColor(PIECE),
                                ));
                            }
                        });
                        card.spawn(text(
                            &format!("{} ({})", piece.name, piece.size()),
                            12.0,
                            BODY,
                        ));
                    });
            }
        });
}

fn spawn_block(pages: &mut ChildSpawnerCommands, block: &Block) {
    match block {
        Heading(title) => {
            pages.spawn((
                Node {
                    margin: UiRect::top(px(10)),
                    ..default()
                },
                children![text(title, 17.0, HEADING)],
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
                BackgroundColor(BLOCK_BACKGROUND),
                children![text(code, 12.0, CODE)],
            ));
        }
        Output(output) => {
            pages.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    padding: UiRect::all(px(8)),
                    border: UiRect::left(px(3)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BorderColor::all(OUTPUT_BORDER),
                BackgroundColor(BLOCK_BACKGROUND),
                children![text("Output", 11.0, DIM), text(output, 12.0, OUTPUT)],
            ));
        }
        Item(name, returns, body) => {
            pages
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                })
                .with_children(|item| {
                    item.spawn(Node {
                        column_gap: px(8),
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(text(name, 13.0, NAME));
                        if !returns.is_empty() {
                            line.spawn(text(&format!("gives: {returns}"), 12.0, RETURNS));
                        }
                    });
                    item.spawn(text(body, 13.0, BODY));
                });
        }
        Pieces => spawn_pieces(pages),
    }
}

/// The guide with its scroll bar, hidden until opened.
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
                        row_gap: px(7),
                        padding: UiRect {
                            left: px(12),
                            right: px(20),
                            top: px(10),
                            bottom: px(14),
                        },
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .observe(scroll::on_wheel)
                .with_children(|pages| {
                    for block in PAGES {
                        spawn_block(pages, block);
                    }
                })
                .id();
            pane.spawn(scroll::scroll_bar(pages)).with_children(|bar| {
                bar.spawn(scroll::thumb()).observe(scroll::on_thumb_drag);
            });
        });
}
