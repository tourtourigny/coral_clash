# A new bot. The game calls decide(state) on each of your turns, and it returns
# one of the moves in legal_moves(state).
#
# This one places its biggest piece where it leaves the most room to grow.
# "How to write a bot" explains every function, and the bots folder in the
# game's Files has more example bots you can copy from.

NAME = "Starter Reef"
COLOR = "#ff7f50"


def decide(state):
    moves = legal_moves(state)
    if not moves:
        return PASS

    # Big pieces first: they only get harder to fit as the reef fills up.
    biggest = max([m.size for m in moves])
    candidates = [m for m in moves if m.size == biggest]

    # Among those, keep the most room to grow next turn.
    best = candidates[0]
    best_room = -1
    for move in candidates:
        room = len(growth_cells(apply(state, move), state.me))
        if room > best_room:
            best = move
            best_room = room
    return best
