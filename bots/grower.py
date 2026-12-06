# Grower
#
# The idea: place the biggest piece, and of all the places it fits, choose the
# one that leaves the most room to grow.
#
# "Room to grow" is the number of growth cells: empty cells where your next
# piece could touch your coral corner to corner. growth_cells gives them.
#
# Good at: it keeps space for its next pieces, so it gets stuck less often.
# Weak at: it ignores pearls (it looks at m.size, not m.points).
#
# Try this:
# - Use m.points instead of m.size so it counts pearls.
# - Print best_room to see how much room each move leaves.

NAME = "Grower"
COLOR = "#f6d55c"


def decide(state):
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])

    best = None
    best_room = -1
    for move in moves:
        # Only look at the biggest pieces.
        if move.size != biggest:
            continue

        # Try the move: apply gives the game as it would be after it.
        # The real game does not change.
        after = apply(state, move)

        # How many cells could my coral grow into after this move?
        room = len(growth_cells(after, state.me))

        # Remember the move that leaves the most room.
        if room > best_room:
            best = move
            best_room = room
    return best
