# Monte Carlo
#
# The idea: instead of guessing which move is good, try it out. For a few
# promising moves, play the rest of the game many times quickly with playout,
# and keep the move whose games end best on average.
#
# "Best" here means: my final score minus the average final score of the other
# three players. Winning is about beating the others, not only scoring a lot.
#
# Good at: it sees what happens at the end of the game, not only this turn.
# Weak at: playout plays the rest of the game a bit randomly, so its guesses
# are rough. And it is slow: it may play at most 3000 playouts per turn.
#
# Try this:
# - Change CANDIDATES and PLAYOUTS. More playouts give better guesses but take
#   longer (a turn may last 2 seconds at most).
# - Choose the shortlist with m.points instead of m.size, to try moves that
#   take pearls.

NAME = "Monte Carlo"
COLOR = "#7b68ee"

# How many moves to try out.
CANDIDATES = 12
# How many games to play for each of those moves.
PLAYOUTS = 25
# How the players play in those quick games:
# "biggest": a random one of their biggest pieces that fit.
# "random": any piece that fits.
POLICY = "biggest"


def shortlist(moves):
    # Keep the big moves: the biggest pieces and the ones one cell smaller.
    biggest = max([m.size for m in moves])
    big = [m for m in moves if m.size >= biggest - 1]
    if len(big) <= CANDIDATES:
        return big

    # Too many: take CANDIDATES of them, spread over the list, so they are
    # in different places on the reef.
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
            # Play the rest of the game once and get the 4 final scores.
            final = playout(after, POLICY)

            # How far ahead of the others did I finish?
            others = (sum(final) - final[me]) / 3.0
            total += final[me] - others

        # The average over all the games played for this move.
        value = total / PLAYOUTS
        if value > best_value:
            best = move
            best_value = value
    return best
