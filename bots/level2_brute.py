# Level 2 - Brute
#
# Always places its biggest piece that fits, anywhere. Big pieces score the most and only get harder
# to fit as the reef fills up, but it pays no attention to where it grows.
import random

NAME = "Brute"
COLOR = "#e8a87c"


def decide(state):
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])
    return random.choice([m for m in moves if m.size == biggest])
