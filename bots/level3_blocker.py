# Level 3 - Blocker
#
# Weighs every move: cells it covers, room it leaves itself to grow, and room it takes away from
# the others. Placing coral on an opponent's growth cells is as useful as growing, because their
# coral can only spread through those cells.

NAME = "Blocker"
COLOR = "#3caea3"

SIZE_WEIGHT = 4.0
MY_ROOM_WEIGHT = 1.0
THEIR_ROOM_WEIGHT = 0.5


def value(state, after):
    me = state.me
    mine = len(growth_cells(after, me))
    theirs = 0
    for player in state.players:
        if player.player != me:
            theirs += len(growth_cells(after, player.player))
    return MY_ROOM_WEIGHT * mine - THEIR_ROOM_WEIGHT * theirs


def decide(state):
    best = None
    best_value = -1000000.0
    for move in legal_moves(state):
        score = SIZE_WEIGHT * move.size + value(state, apply(state, move))
        if score > best_value:
            best = move
            best_value = score
    return best
