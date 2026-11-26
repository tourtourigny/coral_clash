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

Bots see the layout as `ROCKS`, `PEARLS` and `PEARL_POINTS`; rocks read as `-2` in `board(state)`,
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
| `bots/` | Example bots: `starter.py` (the template) and a ladder of five skill levels. |

## Plan

1. **Rules engine** (done): board and start layouts, pieces with all rotations and mirror images,
   move checking, legal move generation, turns and passing, both endings, scores for any state.
2. **Python bots** (done): each bot is a Python file run in the Monty sandbox (as in the Aqua game). It
   sets `NAME` and `COLOR`, and `decide(state)` returns a move. Bots can call `board(state)`,
   `legal_moves(state)`, `scores(state)` and `apply(state, move)` to look ahead.
3. **Example bots and a tournament runner** (done): a ladder from random to look-ahead search.
4. **View** (Bevy, done): the reef bed under water with coral pieces in each bot's colour, and on each
   side of the board that bot's name, score and remaining pieces. Step, play, pause and speed
   controls, and a final scoreboard.
5. **Bot editor and teams:** a code editor in the game (done), teams with join codes and saved bot
   versions in Supabase (done), then co-editing with teammates over the arcade's multiplayer.
6. **Hosting:** a static host or the Ryzome Arcade.

## Writing a bot

A bot is one Python file. It may set its displayed name and coral colour, and must define
`decide(state)`, which returns one of `legal_moves(state)` or `PASS`:

```python
NAME = "Reef Raider"
COLOR = "#ff7f50"

def decide(state):
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])
    return [m for m in moves if m.size == biggest][0]
```

`decide` is only called when the bot has at least one legal move.

| Function | Returns |
| --- | --- |
| `board(state)` | The reef as rows: `board(state)[y][x]` is a seat (0-3), `None` (empty) or `-1` (off the reef). |
| `legal_moves(state, seat=None)` | Every legal `Move` for `seat`, by default the player whose turn it is. |
| `scores(state)` | Each seat's score: the cells its coral covers. |
| `apply(state, move)` | A new state with `move` (or `PASS`) played by the player whose turn it is. `state` is unchanged. |
| `growth_cells(state, seat=None)` | Empty cells where that seat's coral can grow next. |
| `placeable_pieces(state, seat=None)` | Names of that seat's remaining pieces that still fit somewhere. |
| `playout(state, policy="biggest")` | Plays the rest of the game quickly and returns the final scores. Players place a random legal piece (`"random"`) or a random one of their biggest pieces that fit (`"biggest"`). Up to 3000 per turn. |

| Value | Fields |
| --- | --- |
| `state` | `me` (your seat), `turn` (whose turn it is in this state), `turn_number`, `over`, `players`, `memory` |
| `state.players[seat]` | `seat`, `name`, `color`, `score`, `remaining` (names of pieces not yet placed) |
| `Move` | `piece` (name), `orientation`, `x`, `y`, `size`, `cells` (list of `(x, y)`) |
| `PIECES` | Every piece by name: `name`, `size`, `orientations`, `cells` |

`state.memory` is a dict the bot keeps from one turn to the next. The game functions run in the
Rust engine, so looking ahead with `apply` is cheap: a bot that tries every move and counts its
follow-up moves takes about 20 ms per turn. Each turn may use up to 1 second.

Bots run sandboxed: no files, network or clock. `random` is seeded per game, so games replay
exactly. A bot that raises an error or returns an illegal move passes that turn, and the error is
reported with the line in its own code. When two seats would look the same (same bot twice), the
later one gets its seat's default colour and a number after its name.

Try bots against each other:

```bash
cargo run --release -p coral-script --example game -- bots/starter.py bots/level1_drifter.py bots/level5_strategist.py bots/level3_blocker.py
```

## Watching games

```bash
cargo run --release -- [--seed N] [A.py B.py C.py D.py]          # one game
cargo run --release -- --tournament [--rounds N] [A.py ...]        # a mini tournament's example game
```

Missing bots default to the Drifter, Brute, Pearl Diver and a second Brute. Games are played on the 15
garden; `--garden-xl` plays the 14-wide garden, `--garden` the 13-wide one and `--plain` the 12-wide
reef without rocks or pearls. The game is played first, then
shown turn by turn: coral grows out of the reef in each bot's colour, and the last move glows. Each
player's corner shows their name, score and the pieces they still hold, framed while it is their
turn. At the end a ranking appears; in tournament mode it also shows the averages over every
seating and how the example game compares.

Controls: `Space` play/pause, `Left`/`Right` step, `Home`/`End`, `R` replay, `1`-`4` speed, `S`
show/hide the ranking, drag to orbit, scroll to zoom, `T` top-down view, `V` default view.

`--screenshot out.png [--turn N] [--top] [--delay SECONDS]` renders a still offscreen.

### Bot editor

The menu on the right (or `E`) opens the bot editor beside the reef. It lists the three basic bots
(Drifter, Brute and Pearl Diver) plus any bot files given on the command line. Click a bot to edit its code, use the seat buttons
(`N`, `E`, `S`, `W`) to put it in a seat, then **Play match** (or `N` outside the editor) to play
the four seated bots on the reef. Bots with edits are marked `*`, and **Revert edits** restores
the original code. Errors are shown under the editor: a bot that fails to compile stops the match,
and turns that raise an error count as passes. `Tab` indents, a new line keeps the indentation
(one level more after a `:`), and clicking the reef leaves the editor so the replay keys work
again. `--editor` starts with the editor open.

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

#### Organizer setup (once)

The game uses the same free Supabase project as the Aqua game; its tables all start with `coral_`.

1. If the project was paused (free projects pause after a week without use), restore it from the
   Supabase dashboard.
2. **Authentication > Sign In / Providers:** turn on **Allow anonymous sign-ins**. Under
   **Authentication > Rate Limits**, raise the anonymous sign-ins limit (30 per hour per IP by
   default) if a whole class will join from one network.
3. **SQL Editor:** run the files in `supabase/migrations/` in order:
   `20261110000000_coral_teams_and_bots.sql`, then `20261110010000_coral_default_bots.sql`.
4. Create each team and hand out its code:

   ```sql
   select * from public.coral_create_team('Les Coraux');   -- returns the join code, e.g. K7MP-2QXA
   select public.coral_new_join_code('<team id>');         -- replaces a leaked code
   ```

Every team starts with its own copy of the three basic bots (Drifter, Brute and Pearl Diver) as
team bots at version 1, shown as saved by "Coral Clash". Teams change their copies freely; the
originals and other teams' copies stay as they are. Teams created before the second file ran get
their copies when it runs. After changing one of those bots in `bots/`, run
`supabase/generate_default_bots.sh` and apply the regenerated file again: teams created from then
on get the new code, and existing copies are left alone.

Players can only see and change their own team's bots; nobody can create teams or change saved
versions from the game. `supabase/tests/run.sh` checks these rules on a throwaway database in
Docker, then runs the Rust client against PostgREST (the REST layer of Supabase) to check joining,
saving, conflicts, history and leaving end to end.

## Publishing to the Ryzome Arcade

The game runs in the browser on the [Ryzome Arcade](https://arcade.ryzome.ai). `arcade.toml` gives
its title and controls, and keeps it **unlisted**: playable by link, not shown in the catalog. Only
Ryzome accounts with an `@ryzome.ai` or `@playgrounds.network` email can publish.

1. Install the Arcade CLI from the Ryzome repo: `cargo install --path packages/arcade/arcade-cli`.
2. Sign in to the deployed Arcade (the CLI defaults to a local one):
   `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth login`, then read your user ID with
   `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade auth status`.
3. Commit, then push: `scripts/arcade-push.sh <your-user-id>` (pushes to `coral_clash_test`).
4. Follow the build with `ARCADE_API_URL=https://arcade-api.ryzome.ai arcade list`, then play at
   `https://arcade.ryzome.ai/?game=coral_clash`.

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

### Basic bots

Three one-line strategies, the simplest baselines to beat. Each picks at random among the moves
that tie for its choice:

| Bot | Plays |
| --- | --- |
| `level1_drifter.py` (Drifter) | Any legal move. |
| `level2_brute.py` (Brute) | The move covering the most cells, ignoring pearls. |
| `basic_pearl_diver.py` (Pearl Diver) | The move scoring the most points: cells plus pearls. |

On the 14-wide XL garden, each against three copies of another, over every seating (720 games each):

| Bot | vs three Drifters | vs three Brutes | vs three Pearl Divers |
| --- | --- | --- | --- |
| Drifter | | 22.5 vs 32.4 | 18.6 vs 35.6 |
| Brute | 36.0 vs 25.2 | | 26.9 vs 34.0 |
| Pearl Diver | 47.6 vs 22.9 | 40.5 vs 28.8 | |

Counting pearls is worth about 11 points a game over plain greed. In a table with one of each and a
Blocker (480 games), the Pearl Diver averages 41.4, ahead of the Blocker (35.2), the Brute (29.0)
and the Drifter (19.9): the Blocker was tuned on the plain reef and does not look at pearls.

### The skill ladder

Five bots of increasing skill, each a short file to read and copy from. Each level beats three
copies of the level below over every seating on the plain 12-wide reef they were tuned on (a test
checks this):

| Bot | Plays | Average vs three of the level below |
| --- | --- | --- |
| `level1_drifter.py` | Any legal move. | |
| `level2_brute.py` | Its biggest piece that fits, anywhere. | 24.8 vs 17.5 |
| `level3_blocker.py` | Weighs cells covered, its own room to grow and the room it takes from others. | 23.2 vs 20.4 |
| `level4_grower.py` | Biggest piece first, placed where it leaves the most room to grow. | 26.3 vs 22.4 |
| `level5_strategist.py` | Grower that looks ahead: lets the next three players answer, then counts its room. | 25.5 vs 22.4 |

Three more bots try other ways of thinking rather than more of the same greed:

| Bot | Idea | vs three Blockers | vs three Drifters |
| --- | --- | --- | --- |
| `alt_montecarlo.py` (Tidecaster) | Monte Carlo: plays each shortlisted move out 25 times with `playout` and keeps the best average result. | +2.1 | +13.8 |
| `alt_paranoid.py` (Urchin) | Paranoid lookahead: lets the next three players make the reply that hurts it most, then judges what is left. | +0.6 | +12.4 |
| `alt_territory.py` (Cartographer) | Territory: counts the open water it reaches before anyone else. | +3.0 | +11.3 |

Each has knobs to explore at the top of its file (candidates, playouts, policy, weights). The
Monte Carlo bot gains from 10 to 25 playouts per move, then levels off.

Blocking ranks below growing: in a four-player game, cutting off one opponent also helps the other
two. Looking ahead at how the others will answer is what lifts the Strategist above the Grower.

## Mini tournaments

Four bots play every seating (24 games per round), so each bot plays the same number of games from
every seat and next to every other bot. They are ranked by average score, and one game is picked
that ended in exactly that order: the most typical one, with scores closest to the averages. When
no game ended in that order, a game in the same order except for a tie between two bots next to
each other in the ranking is shown instead, and failing that the closest game, labelled as such.

```bash
cargo run --release -p coral-script --example tournament -- [--rounds N] [--seed S] [--width W | --garden] \
    bots/level2_brute.py bots/level3_blocker.py bots/level4_grower.py bots/level5_strategist.py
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

`gap` (in `coral-script`) compares how clearly skill shows: the level 3 bot against levels 1, 2,
a level 3 that skips half its turns, and level 5, in four-player games and in two-player games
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
