# Coral Clash

Four bots grow coral on a round reef. You write one of them in Python. The bot whose coral scores
the most points wins.

![The bot editor next to the reef](media/editor.png)

## Start in 3 minutes

1. Open the game: **https://arcade.ryzome.ai/@user-pjml/coral_clash**
2. Press **E** (or the menu on the right) to open the bot editor.
3. Type your team's join code and your name at the top, then press **Join team**. Your teacher
   gives you the code.
4. Click a bot in the list and change its code. Press a player button (**N**, **E**, **S** or
   **W**) to choose who plays it, then press **Play match**.

The **How to write a bot** button in the editor opens the same guide as this page.

## The rules

- 4 players: North, East, South and West, numbered **0, 1, 2 and 3**. They play in that order.
- Everyone has the same 11 pieces of coral. On your turn you place one piece, turned or flipped
  any way you like.
- Your first piece must cover your start cell, near your corner of the reef.
- Every next piece must touch your own coral **corner to corner**, and **never side by side**.
  Touching other players' coral is allowed.
- Nobody can cover a **rock**. A **pearl** gives **3 extra points** to whoever covers it.
- The game ends when nobody can place a piece.
- **Score:** 1 point per cell your coral covers, plus 3 per pearl. Most points wins.

## The pieces

The number is the piece's size: how many cells it covers.

```text
polyp (1)   bud (2)   rod (3)   elbow (3)   staghorn (4)   hook (4)   fan (4)
#           ##        ###       #           ####           #          ###
                                ##                         #           #
                                                           ##

wave (4)    boulder (4)   plume (5)   star (5)
 ##         ##            ##           #
##          ##            ##          ###
                          #            #
```

Big pieces score more but get harder to fit as the reef fills up, so good bots often place them
first.

## Your first bot

A bot is a small Python program. On each of your turns, the game calls your function
`decide(state)`. It looks at the game and returns the move it wants to play: one of the moves in
`legal_moves(state)`.

```python
import random

NAME = "Reef Raider"     # the name shown beside the reef
COLOR = "#ff7f50"        # the colour of your coral

def decide(state):
    moves = legal_moves(state)    # every move you can play now
    return random.choice(moves)   # pick one at random
```

## Moves

`legal_moves(state)` gives a list of moves. A move is one piece, turned one way, at one place. So
the same piece shows up many times: once for each way it fits.

```python
moves = legal_moves(state)
m = moves[0]
print(len(moves), m.piece, m.size, m.points, m.cells)
```

```text
45 polyp 1 1 [(2, 2)]
```

That is North's first turn: 45 moves, and they all cover the start cell `(2, 2)`. Later, a move
can cover a pearl:

```text
staghorn 4 7 [(3, 5), (4, 5), (5, 5), (6, 5)]
```

This staghorn covers 4 cells and one pearl, so it scores 4 + 3 = 7 points.

A cell is `(x, y)`: `x` counts columns from the left, `y` counts rows from the top, both from 0.

| Write | You get | What it is |
| --- | --- | --- |
| `m.piece` | text | The piece's name, like `"star"`. |
| `m.cells` | list of `(x, y)` | The cells the move covers. |
| `m.size` | number | How many cells it covers. |
| `m.points` | number | The points it scores: its size plus 3 for each pearl it covers. |
| `m.x`, `m.y`, `m.orientation` | numbers | Where the piece goes (top-left corner of its box) and how it is turned. |

## The board

`board(state)` gives the reef as a list of rows, so `board(state)[y][x]` tells you what is on
cell `(x, y)`:

| Value | Means |
| --- | --- |
| `0`, `1`, `2`, `3` | Coral of that player (0 North, 1 East, 2 South, 3 West). |
| `None` | Empty water: coral can grow here. |
| `-1` | Outside the round reef. |
| `-2` | A rock: nobody can cover it. |
| `-3` | A pearl nobody has covered yet: +3 points for whoever does. |

```python
grid = board(state)
print(grid[7])
```

```text
[None, -2, -2, None, -3, None, -2, -2, -2, None, -3, None, -2, -2, None]
```

Row 7 crosses the middle of the reef: rocks, pearls and empty water.

## Find out what your bot is thinking

1. Add `print(...)` inside `decide`.
2. Press **Play match**.
3. Press **Space** to pause, then the **Left** and **Right** arrow keys to go back or forward one
   turn. If the keys do nothing, click the reef first.
4. Read the **Console** under the code. It shows everything printed on the turn you see on the
   reef. Select the text to copy it, or press **Copy**.

```python
def decide(state):
    moves = legal_moves(state)
    best = max([m.points for m in moves])
    print("turn", state.turn_number, "moves:", len(moves), "best:", best)
    return random.choice([m for m in moves if m.points == best])
```

```text
Turn 1 of 48 - Reef Raider (player N):
turn 0 moves: 45 best: 5
```

When your code has a mistake, the Console turns red and tells you the line:

```text
Error: line 4: TypeError: object of type 'int' has no len()
```

That turn counts as a pass. Fix the line and press **Play match** again.

## Ways to build a better bot

1. **Random:** pick any legal move. This is the Drifter.
2. **Greedy:** give every move a score now and keep the best: the biggest piece (`m.size`, the
   Brute) or the most points with pearls (`m.points`, the Pearl Diver).
3. **Look ahead:** try a move with `apply(state, m)` and look at the game it leaves: how much room
   you keep to grow (`growth_cells`), how much room the others lose, which of your pieces still
   fit (`placeable_pieces`). The Grower and the Blocker work like this.

   ```python
   def decide(state):
       def value(m):
           after = apply(state, m)
           room = len(growth_cells(after, state.me))
           return m.points * 3 + room
       return max(legal_moves(state), key=value)
   ```

4. **Simulate:** for a few good moves, play the rest of the game many times with `playout` and keep
   the move with the best average final score. This is the Monte Carlo bot.

## Example bots

Six example bots come with the game. Their code is in **Files** (the button just above this
README), in the `bots` folder. Every file explains how its bot thinks and gives ideas to try. You
can copy from them freely.

| File | Bot | Its idea |
| --- | --- | --- |
| [`drifter.py`](bots/drifter.py) | Drifter | Any move, at random. |
| [`brute.py`](bots/brute.py) | Brute | The biggest piece that fits. |
| [`pearl_diver.py`](bots/pearl_diver.py) | Pearl Diver | The move with the most points now, pearls included. |
| [`grower.py`](bots/grower.py) | Grower | The biggest piece, where it leaves the most room to grow. |
| [`blocker.py`](bots/blocker.py) | Blocker | Size, plus room to grow, minus the others' room. |
| [`monte_carlo.py`](bots/monte_carlo.py) | Monte Carlo | Plays the rest of the game many times to test each move. |

Which one is the best place to start? Try them against each other and find out. The Drifter, Brute
and Pearl Diver are already in the editor's bot list: they are the bots your team has to beat.

## Functions

`player` is a player number (0-3). Leave it out to mean the player whose turn it is: you.

| Write | You get | What it does |
| --- | --- | --- |
| `legal_moves(state, player=None)` | list of moves | Every move the player can play now. |
| `apply(state, move)` | a new state | The game as it would be after the move. The real game does not change. |
| `scores(state)` | list of 4 numbers | Every player's points, in player order, like `[5, 4, 5, 5]`. |
| `board(state)` | list of rows | What is on every cell: see [The board](#the-board). |
| `growth_cells(state, player=None)` | list of `(x, y)` | Empty cells where the player's coral can grow next. |
| `placeable_pieces(state, player=None)` | list of names | The player's pieces that still fit somewhere. |
| `playout(state, policy="biggest")` | list of 4 numbers | Plays the rest of the game quickly at random and gives the final scores. Up to 3000 calls per turn. |

## Values

| Write | You get | What it is |
| --- | --- | --- |
| `state.me` | number | Your player number (0-3). |
| `state.turn_number` | number | How many turns were played before this one. North's first turn is 0, its second is 4. |
| `state.players` | list of 4 players | Each has `player`, `name`, `color`, `score` and `remaining` (pieces not placed yet). |
| `state.memory` | dict | A dictionary your bot keeps from one turn to the next. |
| `PIECES` | dict | Every piece by name, with its `size`, `orientations` and `cells`. |
| `ROCKS`, `PEARLS` | lists of `(x, y)` | Where the rocks and pearls are. |
| `PEARL_POINTS` | number | The bonus for a pearl: 3. |
| `PASS` | | Return it to skip your turn. Rarely useful. |

## Limits

- Each turn may take up to 1 second.
- Bots can't use files, the internet or the clock.
- A bot that crashes or returns something that is not a legal move passes that turn.

## Working as a team

- **Save to team** saves your code as a new version: v1, v2, v3... Every version is kept.
- **Save as team bot**, on an example bot, makes a team copy with the name in the Name box.
- If a teammate saved while you were editing, the game stops you so you don't erase their work.
  **Load theirs** takes their version. **Overwrite with mine** makes yours the latest, and theirs
  stays in History.
- **Refresh** gets your teammates' saves.
- **History** lists the versions. Click one to load it. If you have unsaved changes, the game asks
  first.

## Keys

| Key | Does |
| --- | --- |
| `E` | Open or close the editor |
| `N` | New match (outside the editor) |
| `Space` | Play or pause |
| `Left`, `Right` | One turn back or forward |
| `1` to `4` | Speed |
| `Tab` | Indent code in the editor |

Drag to turn the camera, scroll to zoom, `T` for the view from above.

---

Organizers: see [docs/ORGANIZERS.md](docs/ORGANIZERS.md). Working on the game itself: see
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).
