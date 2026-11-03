# Level 1 - Drifter
#
# Plays any legal move at random.
import random

NAME = "Drifter"
COLOR = "#9ad0ec"


def decide(state):
    return random.choice(legal_moves(state))
