# Plays any legal move.
import random

NAME = "Drifter"
COLOR = "#9ad0ec"


def decide(state):
    moves = legal_moves(state)
    if not moves:
        return PASS
    return random.choice(moves)
