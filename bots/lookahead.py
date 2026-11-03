# Tries every move and keeps the one leaving it the most follow-up moves, biggest pieces first.
NAME = "Lookahead"

def decide(state):
    best = PASS
    best_value = -1
    for move in legal_moves(state):
        after = apply(state, move)
        value = move.size * 10 + len(legal_moves(after, state.me))
        if value > best_value:
            best = move
            best_value = value
    return best
