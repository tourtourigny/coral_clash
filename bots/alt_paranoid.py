# Urchin - paranoid lookahead
#
# Assumes the worst: each of the next three players will place a big piece exactly where it hurts
# Urchin most (taking away the most of its growth cells). It tries its best-looking moves, lets
# those three "attacks" happen, and keeps the move that leaves it best off afterwards: the most
# points still placeable and the most room to grow.

NAME = "Urchin"
COLOR = "#9b2335"

CANDIDATES = 8
# How many of an opponent's big-piece moves to consider when looking for its nastiest reply.
REPLIES = 12


def capacity(state, player):
    total = 0
    for name in placeable_pieces(state, player):
        total += PIECES[name].size
    return total


def nastiest_reply(state, victim):
    """The big-piece move of the player to move that takes the most room from `victim`."""
    moves = legal_moves(state)
    if not moves:
        return PASS
    biggest = max([m.size for m in moves])
    big = [m for m in moves if m.size == biggest]
    if len(big) > REPLIES:
        step = len(big) / REPLIES
        big = [big[int(i * step)] for i in range(REPLIES)]
    worst = big[0]
    worst_room = 1000
    for move in big:
        room = len(growth_cells(apply(state, move), victim))
        if room < worst_room:
            worst = move
            worst_room = room
    return worst


def decide(state):
    me = state.me
    ranked = []
    for move in legal_moves(state):
        after = apply(state, move)
        ranked.append((4 * move.size + len(growth_cells(after, me)), move, after))
    ranked.sort(key=lambda entry: -entry[0])

    best = ranked[0][1]
    best_value = -1000.0
    for (_, move, after) in ranked[:CANDIDATES]:
        future = after
        for _ in range(3):
            if future.over or future.turn == me:
                break
            future = apply(future, nastiest_reply(future, me))
        value = 3 * move.size + capacity(future, me) + len(growth_cells(future, me))
        if value > best_value:
            best = move
            best_value = value
    return best
