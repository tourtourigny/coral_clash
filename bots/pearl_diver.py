# Pearl Diver
#
# The idea: play the move that scores the most points right now, pearls
# included. A pearl is worth 3 extra points.
#
# Good at: it never misses a pearl it can reach this turn.
# Weak at: it only thinks about this turn. It does not care about room to grow
# or about taking room away from the others.
#
# Try this:
# - Print best to see how many points the chosen move scores.
# - Look at PEARLS: the pearls are near the middle. Could you head for them
#   earlier, before the others take them?
import random

NAME = "Pearl Diver"
COLOR = "#d96ba0"


def decide(state):
    moves = legal_moves(state)

    # The most points a move can score now: its size, plus 3 per pearl.
    best = max([m.points for m in moves])

    # Keep only the moves that score that much...
    best_moves = [m for m in moves if m.points == best]

    # ...and pick one of them at random.
    return random.choice(best_moves)
