# Basic - Pearl Diver
#
# The Brute's greedy rule, but on points instead of size: plays whichever legal move scores the
# most right now, pearls included, picking at random among the moves that tie.
import random

NAME = "Pearl Diver"
COLOR = "#d96ba0"


def decide(state):
    moves = legal_moves(state)
    best = max([m.points for m in moves])
    return random.choice([m for m in moves if m.points == best])
