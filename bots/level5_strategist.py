# Level 5 - Strategist
#
# Plays like the Grower (biggest piece first, keeping room to grow) but looks ahead before
# committing. For its few most promising moves it imagines the next three players answering the
# way a Grower would, then counts the room it still has. A move that looks roomy now but is easy
# for the others to cut off loses to one whose growth cells survive their replies.

NAME = "Strategist"
COLOR = "#ed553b"

# How many of the best-looking moves to study in depth.
CANDIDATES = 6
# Weight of the room right after the move, next to the room left after the replies.
IMMEDIATE_WEIGHT = 0.25


def grower_move(state):
    """The move a Grower would make for the player whose turn it is in `state`."""
    moves = legal_moves(state)
    if not moves:
        return PASS
    biggest = max([m.size for m in moves])
    best = None
    best_room = -1
    for move in moves:
        if move.size != biggest:
            continue
        room = len(growth_cells(apply(state, move), state.turn))
        if room > best_room:
            best = move
            best_room = room
    return best


def decide(state):
    me = state.me
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])

    ranked = []
    for move in moves:
        if move.size == biggest:
            after = apply(state, move)
            ranked.append((len(growth_cells(after, me)), move, after))
    ranked.sort(key=lambda entry: -entry[0])

    best = ranked[0][1]
    best_value = -1000000.0
    for (room_now, move, after) in ranked[:CANDIDATES]:
        future = after
        for _ in range(3):
            if future.over:
                break
            future = apply(future, grower_move(future))
        value = len(growth_cells(future, me)) + IMMEDIATE_WEIGHT * room_now
        if value > best_value:
            best = move
            best_value = value
    return best
