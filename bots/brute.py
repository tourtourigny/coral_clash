# Brute
#
# The idea: always place the biggest piece that fits.
#
# Good at: big pieces get harder to fit as the reef fills up, so placing them
# first is a good habit.
# Weak at: it ignores pearls, and it does not care where it grows, so it can
# block itself in.
#
# Try this:
# - Use m.points instead of m.size: the bot then also counts pearls.
#   (That is the Pearl Diver.)
# - Among the biggest moves, pick the one closest to the middle of the reef.
import random

NAME = "Brute"
COLOR = "#e8a87c"


def decide(state):
    moves = legal_moves(state)

    # The size of the biggest piece that fits somewhere.
    biggest = max([m.size for m in moves])

    # Keep only the moves with a piece that big...
    big_moves = [m for m in moves if m.size == biggest]

    # ...and pick one of them at random.
    return random.choice(big_moves)
