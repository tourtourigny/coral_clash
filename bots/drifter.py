# Drifter
#
# The idea: play any move, at random.
#
# Good at: nothing! It is the simplest bot that works, so it is a good start.
# Weak at: it does not care about size, pearls or room to grow.
#
# Try this:
# - Add print(len(legal_moves(state))) in decide, play a match and read the Console.
# - Change NAME and COLOR to make the bot yours.
import random

NAME = "Drifter"
COLOR = "#9ad0ec"


def decide(state):
    # Every move you can play now. The list is never empty: when you can't
    # play, the game skips your turn without asking.
    moves = legal_moves(state)

    # Pick one of them at random.
    return random.choice(moves)
