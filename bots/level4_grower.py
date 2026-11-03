# Level 4 - Grower
#
# Biggest piece first, placed where it leaves the most room to grow: after the move it counts its
# growth cells (where its next pieces could go) and keeps the move with the most.

NAME = "Grower"
COLOR = "#f6d55c"


def decide(state):
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])
    best = None
    best_room = -1
    for move in moves:
        if move.size != biggest:
            continue
        room = len(growth_cells(apply(state, move), state.me))
        if room > best_room:
            best = move
            best_room = room
    return best
