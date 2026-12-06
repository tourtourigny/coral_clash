# Blocker
#
# The idea: give every move a score made of three parts, then play the move
# with the best score:
#   + the size of the piece (bigger is better)
#   + the room it leaves me to grow
#   - the room the other players still have
#
# Your coral can only spread through your growth cells. So covering another
# player's growth cells blocks them, which is as good as growing yourself.
#
# Good at: it grows and gets in the others' way at the same time.
# Weak at: it ignores pearls (it looks at move.size, not move.points).
#
# Try this:
# - Change the three WEIGHTs below and play matches to see what works best.
# - Use move.points instead of move.size so it counts pearls.

NAME = "Blocker"
COLOR = "#3caea3"

# How much each part of the score counts.
SIZE_WEIGHT = 4.0
MY_ROOM_WEIGHT = 1.0
THEIR_ROOM_WEIGHT = 0.5


def room_score(state, after):
    me = state.me

    # My room to grow after the move.
    mine = len(growth_cells(after, me))

    # The other players' room to grow, added up.
    theirs = 0
    for player in state.players:
        if player.player != me:
            theirs += len(growth_cells(after, player.player))

    return MY_ROOM_WEIGHT * mine - THEIR_ROOM_WEIGHT * theirs


def decide(state):
    best = None
    best_score = -1000000.0
    for move in legal_moves(state):
        # Try the move without playing it.
        after = apply(state, move)

        score = SIZE_WEIGHT * move.size + room_score(state, after)

        # Remember the move with the best score.
        if score > best_score:
            best = move
            best_score = score
    return best
