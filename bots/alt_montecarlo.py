# Tidecaster - Monte Carlo
#
# Does not judge positions with rules of thumb. For a shortlist of moves it plays the rest of the
# game out many times at random (playout) and keeps the move whose games end best on average:
# its own final score minus the average of the others.
#
# The shortlist favours big pieces but spreads across the board, so the playouts compare really
# different ideas. More playouts per move give steadier estimates but take longer.

NAME = "Tidecaster"
COLOR = "#7b68ee"

CANDIDATES = 12
PLAYOUTS = 25
# "biggest": players in the simulated games place a random one of their biggest pieces.
# "random": any legal piece. Biggest plays more like real opponents.
POLICY = "biggest"


def shortlist(moves):
    biggest = max([m.size for m in moves])
    big = [m for m in moves if m.size >= biggest - 1]
    if len(big) <= CANDIDATES:
        return big
    step = len(big) / CANDIDATES
    return [big[int(i * step)] for i in range(CANDIDATES)]


def decide(state):
    me = state.me
    best = None
    best_value = -1000.0
    for move in shortlist(legal_moves(state)):
        after = apply(state, move)
        total = 0.0
        for _ in range(PLAYOUTS):
            final = playout(after, POLICY)
            others = (sum(final) - final[me]) / 3.0
            total += final[me] - others
        value = total / PLAYOUTS
        if value > best_value:
            best = move
            best_value = value
    return best
