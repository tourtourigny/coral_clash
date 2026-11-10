PASS = None


def _seat(state, seat):
    if seat is None:
        return state.turn
    return seat


def _move_tuple(move):
    if move is None:
        return None
    if not hasattr(move, "piece") or not hasattr(move, "orientation"):
        raise TypeError("expected a move from legal_moves(state), or PASS")
    return (move.piece, move.orientation, move.x, move.y)


def board(state):
    """The reef as rows: board(state)[y][x] is a seat number (0-3), None (empty), -1 (off the reef)
    or -2 (a rock)."""
    return _board(state.id)


def legal_moves(state, seat=None):
    """Every legal move for `seat`, by default the player whose turn it is in `state`."""
    return _legal_moves(state.id, _seat(state, seat))


def scores(state):
    """The score of every seat in `state`: the number of cells their coral covers."""
    return _scores(state.id)


def apply(state, move):
    """A new state with `move` (or PASS) played by the player whose turn it is. `state` is unchanged."""
    return _apply(state.id, _move_tuple(move))


def growth_cells(state, seat=None):
    """Empty cells where `seat`'s coral can grow next: every legal move covers one of them."""
    return _growth(state.id, _seat(state, seat))


def placeable_pieces(state, seat=None):
    """Names of `seat`'s remaining pieces that still fit somewhere on the reef."""
    return _placeable(state.id, _seat(state, seat))


def playout(state, policy="biggest"):
    """Plays the rest of the game quickly and returns every seat's final score. Each player
    places a random legal piece ("random") or a random one of its biggest pieces that fit
    ("biggest"). Each call is a different random game; up to 3000 calls per turn."""
    return _playout(state.id, policy)


PIECES = _pieces()
ROCKS, PEARLS, PEARL_POINTS = _layout()
