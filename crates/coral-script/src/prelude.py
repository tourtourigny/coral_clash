PASS = None


def _player(state, player, seat):
    if player is None:
        player = seat
    if player is None:
        return state.turn
    return player


def _move_tuple(move):
    if move is None:
        return None
    if not hasattr(move, "piece") or not hasattr(move, "orientation"):
        raise TypeError("expected a move from legal_moves(state) or make_move(state, cells), or PASS")
    return (move.piece, move.orientation, move.x, move.y)


def board(state):
    """The reef as rows: board(state)[y][x] is a player number (0-3), None (empty), -1 (off the
    reef), -2 (a rock) or -3 (a pearl nobody covers yet)."""
    return _board(state.id)


def legal_moves(state, player=None, seat=None):
    """Every legal move for `player`, by default the player whose turn it is in `state`."""
    return _legal_moves(state.id, _player(state, player, seat))


def make_move(state, cells, player=None):
    """The move that covers exactly `cells`, a list of (x, y) in any order. The game finds which
    piece it is and how it is turned. Raises ValueError, saying why, when `player` (by default the
    player whose turn it is in `state`) can't play it."""
    return _make_move(state.id, _player(state, player, None), list(cells))


def scores(state):
    """The score of every player in `state`: cells covered plus pearl points."""
    return _scores(state.id)


def apply(state, move):
    """A new state with `move` (or PASS) played by the player whose turn it is. `state` is unchanged."""
    return _apply(state.id, _move_tuple(move))


def growth_cells(state, player=None, seat=None):
    """Empty cells where `player`'s coral can grow next: every legal move covers one of them."""
    return _growth(state.id, _player(state, player, seat))


def placeable_pieces(state, player=None, seat=None):
    """Names of `player`'s remaining pieces that still fit somewhere on the reef."""
    return _placeable(state.id, _player(state, player, seat))


def distances(state, player=None, seat=None):
    """How far every cell is from `player`'s next pieces, as rows like board(state): 0 on its
    growth cells, then 1 more for each step side to side through cells it could still cover.
    None where its coral can never get to."""
    return _distances(state.id, _player(state, player, seat))


def territory(state):
    """For every cell, as rows like board(state), the player whose coral is fewest steps away
    (see distances). None when nobody can get there, or when the closest players tie."""
    return _territory(state.id)


def playout(state, policy="biggest"):
    """Plays the rest of the game quickly and returns every player's final score. Each player
    places a random legal piece ("random") or a random one of its biggest pieces that fit
    ("biggest"). Each call is a different random game; up to 3000 calls per turn."""
    return _playout(state.id, policy)


PIECES = _pieces()
ROCKS, PEARLS, PEARL_POINTS = _layout()
