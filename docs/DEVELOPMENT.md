# Development

The engine, the viewer, the example bots, experiments and publishing. The rules and the bot
API for participants are in the [README](../README.md).

## Rules in detail

- **Reef bed:** a circle of 112 cells, 12 cells across at its widest.
- **Coral:** each player has the same 11 pieces (39 cells): polyp (1), bud (2), rod (3),
  elbow (3), staghorn (4), hook (4), fan (4), wave (4), boulder (4), plume (5) and star (5).
  Pieces can be turned and flipped.
- **Turns:** North, East, South, West in turn. On your turn you place one piece or pass.
- **First piece:** must cover your start cell. Nobody may cover another player's start cell.
- **Growing:** every later piece must touch your own coral at a corner, and must never share an
  edge with it. Touching other players' coral is allowed anywhere.
- **End:** when no player can place a piece, or after three full rounds in which nobody placed one.
- **Score:** the number of cells your coral covers at that moment, plus 3 for each pearl it covers.

The standard game is the **15 garden**: a 15-wide reef with diagonal starts, rocks and pearls (see
below). It is what `RulesConfig::default()`, the viewer, the game runner and the tournament example
use. `RulesConfig::plain()` is the earlier standard, the 12-wide reef with **diagonal** starts and
no rocks or pearls, chosen after the balance experiments below. Three start layouts are available to compare: **centre** (four start cells around the middle,
one towards each side), **edge** (one start cell on the rim at the middle of each side) and
**diagonal** (one start cell on the rim on each diagonal). `RulesConfig::sized(width, layout)`
builds other board sizes.

On the plain reef the pieces add up to 156 cells for 112 cells, so no game can place everything. In random
play the reef ends about two-thirds full, and players cover 17 to 20 cells on average.

Each bot will choose its own displayed name and coral colour.

### Rocks and pearls (the garden reef)

`RulesConfig::garden()` is a 13-wide reef with 13 rocks (cells nobody can cover) and 8 pearls
(+3 points to whoever covers them), mirrored across both axes so every corner faces the same
layout:

```text
        . . . . .
    . . . . # . . . .
  . n . . . # . . . e .
  . . . . . . . . . . .
. . . . # . o . # . . . .
. . . . . o . o . . . . .
. # # . o . # . o . # # .
. . . . . o . o . . . . .
. . . . # . o . # . . . .
  . . . . . . . . . . .
  . w . . . # . . . s .
    . . . . # . . . .
        . . . . .
```

`RulesConfig::garden_xl()` is the same layout on a 14-wide reef (`--garden-xl`). With an even width the mirror axes run between two columns, so the centre
rock is a 2 by 2 block, the walls are two cells thick and 12 pearls ring the middle: 24 rocks and
132 playable cells. It was the standard game before the 15 garden.

`RulesConfig::garden_wide()`, the standard game, is the garden on a 15-wide reef: a rock cross in
the centre, two-rock walls between corners, a rock on each diagonal and 12 pearls around the
middle, for 17 rocks and 160 playable cells:

```text
          . . . . .
      . . . . # . . . .
    n . . . . # . . . . e
  . . . . . . . . . . . . .
  . . . # . . o . . # . . .
. . . . . . o . o . . . . . .
. . . . . o . # . o . . . . .
. # # . o . # # # . o . # # .
. . . . . o . # . o . . . . .
. . . . . . o . o . . . . . .
  . . . # . . o . . # . . .
  . . . . . . . . . . . . .
    w . . . . # . . . . s
      . . . . # . . . .
          . . . . .
```

With the standard line-up (Drifter, Brute, Pearl Diver, Brute) the bots average 23.8, 33.4 and
47.6, against 20.9, 30.0 and 42.6 on the 14-wide XL garden, and a player places every piece in
5.8% of games instead of 1.1% (`wide` experiment below).

Bots see the layout as `ROCKS`, `PEARLS` and `PEARL_POINTS`; rocks read as `-2` and uncovered pearls as `-3` in `board(state)`,
and every move has `points` (its cells plus any pearl bonus) next to `size`.

## Layout

| Path | What it is |
| --- | --- |
| `crates/coral-rules` | Turn-based rules engine: board, pieces, legal moves, scores. No dependencies. |
| `crates/coral-script` | Runs bots written in Python in the [Monty](https://github.com/pydantic/monty) sandbox. |
| `crates/coral-view` | Bevy view: the reef under the sea, coral in each bot's colour, a panel per player, and the bot editor. |
| `crates/coral-online` | Teams and saved bots in Supabase: anonymous sign-in, join codes, versions with conflict checks. |
| `supabase/` | The database schema and access rules, with tests that run them in Docker. |
| `src/main.rs` | The viewer: plays a game or a mini tournament between four bots and shows it. |
| `bots/` | Six example bots for participants, explained for beginners. |

## Plan

1. **Rules engine** (done): board and start layouts, pieces with all rotations and mirror images,
   move checking, legal move generation, turns and passing, both endings, scores for any state.
2. **Python bots** (done): each bot is a Python file run in the Monty sandbox (as in the Aqua game). It
   sets `NAME` and `COLOR`, and `decide(state)` returns a move. Bots can call `board(state)`,
   `legal_moves(state)`, `scores(state)` and `apply(state, move)` to look ahead.
3. **Example bots and a tournament runner** (done): six bots, from random to Monte Carlo.
4. **View** (Bevy, done): the reef bed under water with coral pieces in each bot's colour, and on each
   side of the board that bot's name, score and remaining pieces. Step, play, pause and speed
   controls, and a final scoreboard.
5. **Bot editor and teams:** a code editor in the game (done), teams with join codes and saved bot
   versions in Supabase (done), then co-editing with teammates over the arcade's multiplayer.
6. **Hosting:** a static host or the Ryzome Arcade.

## Watching games

```bash
cargo run --release -- [--seed N] [A.py B.py C.py D.py]          # one game
cargo run --release -- --tournament [--rounds N] [A.py ...]        # a mini tournament's example game
```

Missing bots default to the Drifter, Brute, Pearl Diver and a second Brute. Games are played on the 15
garden; `--garden-xl` plays the 14-wide garden, `--garden` the 13-wide one and `--plain` the 12-wide
reef without rocks or pearls. The game is played first, then
shown turn by turn: coral grows out of the reef in each bot's colour, and the last move glows. Each
player's corner shows their name, score, last and slowest turn times and the pieces they still hold, framed while it is their
turn. At the end a ranking appears; in tournament mode it also shows the averages over every
seating and how the example game compares.

Controls: `Space` play/pause, `Left`/`Right` step, `Home`/`End`, `R` replay, `1`-`4` speed, `S`
show/hide the ranking, drag to orbit, scroll to zoom, `T` top-down view, `V` default view.

`--screenshot out.png [--turn N] [--top] [--delay SECONDS]` renders a still offscreen.

### Bot editor

The menu on the right (or `E`) opens the bot editor beside the reef. It lists the three basic bots
(Drifter, Brute and Pearl Diver) plus any bot files given on the command line. Click a bot to edit its code, use the player buttons
(`N`, `E`, `S`, `W`) to choose who plays it, then **Play match** (or `N` outside the editor) to play
the four bots on the reef. Bots with edits are marked `*`, and **Revert edits** restores
the original code. Messages, errors and what the bots print are shown in the Console under the editor: a bot that fails to compile stops the match,
and turns that raise an error count as passes. `Tab` indents, a new line keeps the indentation
(one level more after a `:`), and clicking the reef leaves the editor so the replay keys work
again. Drag the panel's left edge to resize it and double-click that edge to go back to 600 pixels; it stays
that wide until you quit. `--editor` starts with the editor open.

Edits to example bots live in memory until you quit. To keep bots, join a team.

### Teams

Type your team's join code and your name at the top of the editor, then **Join team**. No account
is needed: the game signs in anonymously and remembers the device (natively in
`~/.config/coral-clash/session.json`, in the browser in `localStorage`), so you stay in the team
next time.

- The team's bots appear under the example bots, labelled with their version (`reefer v3`).
- **Save to team** saves the code as a new version, with an optional note. Every version is kept.
- **Save as team bot**, on an example bot, makes a team copy named after the Name box.
- If a teammate saved a newer version while you were editing, the save is refused, so nobody
  overwrites work they have not seen. **Load theirs** takes their version; **Overwrite with mine**
  saves yours on top (theirs stays in the history).
- **Refresh** fetches teammates' saves. Bots you have not edited follow the latest version; edited
  ones keep your edits and show `(newer online)`.
- **History** lists the latest versions; click one to load it, then **Save to team** to make it the
  latest again.
- **Leave** leaves the team on this device.

To try teamwork on one computer, run a second copy as another player:
`CORAL_SESSION_FILE=/tmp/second.json cargo run --release -- --editor`.

## Publishing to the Ryzome Arcade

The game runs in the browser on the [Ryzome Arcade](https://arcade.ryzome.ai). `arcade.toml` gives
its title and controls, and keeps it **unlisted**: playable by link, not shown in the catalog. Only
Ryzome accounts with an `@ryzome.ai` or `@playgrounds.network` email can publish.

1. Install the Arcade CLI from the Ryzome repo: `cargo install --path packages/arcade/arcade-cli`.
2. Sign in to the deployed Arcade (the CLI defaults to a local one):
   `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth login`, then read your user ID with
   `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth status`.
3. Commit, then push: `scripts/arcade-push.sh <your-user-id>` (pushes to `coral_clash`).
4. Follow the build with `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade list`, then play at
   `https://arcade.ryzome.ai/@<your-username>/coral_clash`.

The Arcade receives the whole history on every push and refuses packs over 4 MiB (HTTP 413), so
the script pushes one commit with the current files and no parents, replacing the Arcade's
`main`.

The Arcade builds each push with Cargo's `dev` profile and forces every crate to opt-level 1 and
no debug info, in 780 seconds at most. `Cargo.toml` names the bot sandbox (Monty) and the game
engine crates so they keep opt-level 3 and tournaments stay quick in the browser; a cold build with
the Arcade's settings takes about 400 seconds with 4 jobs on a fast machine. The game uses Bevy
0.20.1, the version of the Arcade's own crates, so builds can share their cache.

`arcade.toml` also points at the store thumbnail and gallery in `media/`. They are screenshots
from the viewer:

```bash
cargo run --release -- --screenshot media/thumbnail.png --size 1280x720 --turn 29
cargo run --release -- --screenshot media/editor.png --size 1600x900 --editor --turn 20
```

The Arcade's `arcade-core` crate is not used: it brings in all of Bevy and the Arcade's Python
scripting, which took a cold build from 398 to 700 seconds and the download from 27 to 34 MB.

## Example bots

`bots/` holds six example bots for participants, with no difficulty levels: they are meant to be
tried against each other. Each file explains its idea for beginners and lists changes to try.
The Drifter, Brute and Pearl Diver are the bots teams have to beat: they are the editor's example
bots and every team starts with a copy of them.

| Bot | Plays |
| --- | --- |
| `drifter.py` (Drifter) | Any legal move. |
| `brute.py` (Brute) | The move covering the most cells, ignoring pearls. |
| `pearl_diver.py` (Pearl Diver) | The move scoring the most points: cells plus pearls. |
| `grower.py` (Grower) | Its biggest piece, where it leaves the most room to grow. |
| `blocker.py` (Blocker) | Weighs cells covered, its own room to grow and the room it takes from others. |
| `monte_carlo.py` (Monte Carlo) | Plays each shortlisted move out 25 times with `playout` and keeps the best average result. |

The code a new bot starts from in the editor is `crates/coral-script/src/new_bot.py`.

On the 15 garden, each bot against three copies of another, over every seating (24 games each):

| Bot | Against three | Average | Theirs |
| --- | --- | --- | --- |
| Brute | Drifters | 41.5 | 28.0 |
| Blocker | Brutes | 41.0 | 33.0 |
| Grower | Brutes | 40.8 | 33.3 |
| Grower | Blockers | 37.0 | 39.3 |
| Pearl Diver | Blockers | 36.9 | 36.8 |
| Pearl Diver | Growers | 35.2 | 36.7 |
| Monte Carlo | Pearl Divers | 41.0 | 33.8 |

The Blocker and the Grower were tuned on the plain reef and ignore pearls; on the garden they are
about as strong as the Pearl Diver.

On the 14-wide XL garden (720 games each):

| Bot | vs three Drifters | vs three Brutes | vs three Pearl Divers |
| --- | --- | --- | --- |
| Drifter | | 22.5 vs 32.4 | 18.6 vs 35.6 |
| Brute | 36.0 vs 25.2 | | 26.9 vs 34.0 |
| Pearl Diver | 47.6 vs 22.9 | 40.5 vs 28.8 | |

## Mini tournaments

Four bots play every seating (24 games per round), so each bot plays the same number of games from
every seat and next to every other bot. They are ranked by average score, and one game is picked
that ended in exactly that order: the most typical one, with scores closest to the averages. When
no game ended in that order, a game in the same order except for a tie between two bots next to
each other in the ranking is shown instead, and failing that the closest game, labelled as such.

```bash
cargo run --release -p coral-script --example tournament -- [--rounds N] [--seed S] [--width W | --garden] \
    bots/brute.py bots/blocker.py bots/grower.py bots/monte_carlo.py
```

The 15 garden is used unless `--width W` (a plain reef that wide), `--garden` (13 wide) or
`--garden-xl` (14 wide) is given.

```text
rank  bot                        average  best  worst   wins  avg place
1     Lookahead                    28.00    35     21   12.0       1.58
2     Starter Reef                 26.71    35     20   11.0       1.60
3     Drifter                      17.92    25      9    1.0       3.17
4     Drifter (2)                  15.54    23     10    0.0       3.65

Example game: game 3 ended in exactly the same order as the averages.
```

The example game is printed with its reef and a command that replays it move by move. In code,
`run_tournament` returns every game, the standings and the example game.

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

`gap` (in `coral-script`) compares how clearly skill shows: the Blocker against the Drifter, the
Brute, a Blocker that skips half its turns and the Grower, in four-player games and in two-player games
(`RulesConfig::two_player(width)`: one colour each, opposite ends of a diagonal) on 12, 11 and
10-wide reefs:

```bash
cargo run --release -p coral-script --example gap -- 400
```

`wide` (in `coral-script`) compares 15-wide layouts (plain, pearls only, and three with rocks and
pearls mirrored across both axes, one of them the standard 15 garden) with the 14-wide XL garden, playing the standard line-up
of Drifter, Brute, Pearl Diver and Brute in every seating; it prints each map, each bot's average
score and how often anyone placed every piece:

```bash
cargo run --release -p coral-script --example wide -- 40
```

`layouts` (in `coral-script`) measures every bot against three Blockers on the plain 12 and 13-wide
reefs, rocks only, pearls only and the full garden on 13 and 14 wide, to see which layout spreads
the bots apart and how often anyone places every piece:

```bash
cargo run --release -p coral-script --example layouts -- 400
```

`skill` plays line-ups of different bots (expert, greedy, random, and bots that skip half their
turns) once per seating, 24 seatings per round, and reports each bot's average score, how often it
reaches the maximum and its share of wins.
