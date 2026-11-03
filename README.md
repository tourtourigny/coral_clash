# Coral Clash

A four-player strategy game for programmed bots. Each player grows a reef of coral pieces on a
round reef bed; the player whose coral covers the most cells wins.

## Rules

- **Reef bed:** a circle of 112 cells, 12 cells across at its widest.
- **Coral:** each player has the same 11 pieces (39 cells): polyp (1), bud (2), rod (3),
  elbow (3), staghorn (4), hook (4), fan (4), wave (4), boulder (4), plume (5) and star (5).
  Pieces can be turned and flipped.
- **Turns:** North, East, South, West in turn. On your turn you place one piece or pass.
- **First piece:** must cover your start cell. Nobody may cover another player's start cell.
- **Growing:** every later piece must touch your own coral at a corner, and must never share an
  edge with it. Touching other players' coral is allowed anywhere.
- **End:** when no player can place a piece, or after three full rounds in which nobody placed one.
- **Score:** the number of cells your coral covers at that moment.

Three start layouts are available to compare: **centre** (four start cells around the middle,
one towards each side), **edge** (one start cell on the rim at the middle of each side) and
**diagonal** (one start cell on the rim on each diagonal). `RulesConfig::sized(width, layout)`
builds other board sizes.

The pieces add up to 156 cells for a 112-cell reef, so no game can place everything. In random
play the reef ends about two-thirds full, and players cover 17 to 20 cells on average.

Each bot will choose its own displayed name and coral colour.

## Layout

| Path | What it is |
| --- | --- |
| `crates/coral-rules` | Turn-based rules engine: board, pieces, legal moves, scores. No dependencies. |

## Plan

1. **Rules engine** (done): board and start layouts, pieces with all rotations and mirror images,
   move checking, legal move generation, turns and passing, both endings, scores for any state.
2. **Python bots:** each bot is a Python file run in the Monty sandbox (as in the Aqua game). It
   sets `NAME` and `COLOR`, and `decide(state)` returns a move. Bots can call `board(state)`,
   `legal_moves(state)`, `scores(state)` and `apply(state, move)` to look ahead.
3. **Example bots and a tournament runner:** a ladder from random to look-ahead search.
4. **View** (Bevy): the reef bed under water with coral pieces in each bot's colour, and on each
   side of the board that bot's name, score and remaining pieces. Step, play, pause and speed
   controls, and a final scoreboard.
5. **Browser app, teams and bot editor:** join codes, saved bot versions and a code editor, reusing
   the Aqua setup (Supabase free tier).
6. **Hosting:** a static host or the Ryzome Arcade.

## Using the engine

```rust
use coral_rules::{Move, Rules, RulesConfig, StartLayout};

let rules = Rules::new(RulesConfig::with_start(StartLayout::Center));
let mut state = rules.initial_state();
while !state.is_over() {
    let moves = rules.legal_moves(&state);        // for the player whose turn it is
    let mv = moves.first().map_or(Move::Pass, |&p| Move::Place(p));
    state = rules.apply(&state, mv)?;             // returns a new state
}
let scores = rules.scores(&state);                // cells covered, North, East, South, West
println!("{}", rules.render(&state));
```

A move is `(piece, orientation, x, y)`: the piece's chosen orientation is laid so the top-left
corner of its bounding box is at `(x, y)`. `legal_moves` lists every legal move in a fixed order, so games are
reproducible.

## Development

```bash
cargo test --release
cargo clippy --all-targets -- -D warnings
cargo build --target wasm32-unknown-unknown
cargo run --release -p coral-rules --example playout -- 300   # random games, both layouts
cargo run --release -p coral-rules --example balance -- 2000  # balance by size, start, handicap
cargo run --release -p coral-rules --example skill -- 20      # mixed-skill line-ups, every seating
```

`balance` plays random and greedy bots on 12, 13 and 14-wide boards with each start layout, with
four equal bots, with one seat never playing, and with one seat skipping half its turns.

`skill` plays line-ups of different bots (expert, greedy, random, and bots that skip half their
turns) once per seating, 24 seatings per round, and reports each bot's average score, how often it
reaches the maximum and its share of wins.
