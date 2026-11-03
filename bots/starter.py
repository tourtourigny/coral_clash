# Starter bot. decide(state) is called on each of your turns and returns one of
# legal_moves(state), or PASS.
#
# Game functions:  board(state)  legal_moves(state, seat=None)  scores(state)
#                  apply(state, move)  growth_cells(state, seat=None)
# State:           state.me, state.turn, state.turn_number, state.players (name, color,
#                  score, remaining), state.memory (a dict kept between your turns)
# Constants:       PIECES (every piece by name), PASS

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
