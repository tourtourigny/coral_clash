use std::collections::VecDeque;
use std::fmt;

use crate::board::{Board, Cell, PLAYERS, PlayerId, RulesConfig};
use crate::piece::{Piece, normalise};

/// Laying one piece: which piece, which of its orientations, and where the orientation's (0, 0)
/// goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Placement {
    pub piece: u8,
    pub orientation: u8,
    pub x: i8,
    pub y: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    Place(Placement),
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    GameOver,
    /// The seat does not take part in this game.
    NotPlaying,
    UnknownPiece,
    PieceAlreadyPlaced,
    OffBoard,
    Occupied,
    /// Covers another player's start cell.
    StartCellReserved,
    /// A player's first piece must cover their start cell.
    MustCoverStart,
    /// Shares an edge with one of the player's own pieces.
    TouchesOwnEdge,
    /// Does not touch any of the player's own pieces at a corner.
    NoCornerContact,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MoveError::GameOver => "the game is over",
            MoveError::NotPlaying => "that seat is not playing in this game",
            MoveError::UnknownPiece => "there is no such piece or orientation",
            MoveError::PieceAlreadyPlaced => "that piece is already on the board",
            MoveError::OffBoard => "the piece goes off the reef or onto a rock",
            MoveError::Occupied => "the piece overlaps another piece",
            MoveError::StartCellReserved => "the piece covers another player's start cell",
            MoveError::MustCoverStart => "the first piece must cover your start cell",
            MoveError::TouchesOwnEdge => "the piece shares an edge with your own coral",
            MoveError::NoCornerContact => "the piece must touch your own coral at a corner",
        })
    }
}

impl std::error::Error for MoveError {}

/// Why the game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// No player had a legal placement left.
    NoMovesLeft,
    /// Nobody placed a piece for the configured number of full rounds.
    Stalled,
}

/// The state of a game. It is a plain value: cloning it is cheap, so bots can look ahead by
/// applying moves to copies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameState {
    /// Owner of each board slot (see [`Board::index`]); `None` when empty or off the board.
    pub cells: Vec<Option<PlayerId>>,
    /// Bit `i` is set while the player still holds piece `i`.
    pub remaining: [u32; PLAYERS],
    pub current: PlayerId,
    /// Turns taken so far, passes included.
    pub turn: u32,
    /// Consecutive turns without a placement.
    pub idle_turns: u32,
    pub history: Vec<(PlayerId, Move)>,
    pub ending: Option<Ending>,
}

impl GameState {
    pub fn is_over(&self) -> bool {
        self.ending.is_some()
    }

    pub fn has_piece(&self, player: PlayerId, piece: usize) -> bool {
        self.remaining[player.index()] & (1 << piece) != 0
    }

    pub fn owner(&self, board: &Board, cell: Cell) -> Option<PlayerId> {
        board.index(cell).and_then(|i| self.cells[i])
    }

    /// Whether the player has placed at least one piece.
    pub fn has_started(&self, player: PlayerId, piece_count: usize) -> bool {
        self.remaining[player.index()] != full_set(piece_count)
    }
}

fn full_set(piece_count: usize) -> u32 {
    if piece_count >= 32 {
        u32::MAX
    } else {
        (1u32 << piece_count) - 1
    }
}

/// The fixed rules of a game: board shape, start cells and pieces. All play goes through it.
#[derive(Clone, Debug)]
pub struct Rules {
    pub config: RulesConfig,
    pub board: Board,
    pub pieces: Vec<Piece>,
}

impl Rules {
    pub fn new(config: RulesConfig) -> Self {
        assert!(config.pieces.len() <= 32, "at most 32 pieces per player");
        let board = Board::new(&config);
        let pieces = config.pieces.iter().map(Piece::new).collect();
        Self {
            config,
            board,
            pieces,
        }
    }

    pub fn initial_state(&self) -> GameState {
        GameState {
            cells: vec![None; self.board.slots()],
            remaining: [full_set(self.pieces.len()); PLAYERS],
            current: self.next_playing(PlayerId(3)),
            turn: 0,
            idle_turns: 0,
            history: Vec::new(),
            ending: None,
        }
    }

    /// The board cells a placement would cover, which may be off the board.
    pub fn cells_of(&self, placement: Placement) -> Option<impl Iterator<Item = Cell> + '_> {
        let orientation = self
            .pieces
            .get(usize::from(placement.piece))?
            .orientations
            .get(usize::from(placement.orientation))?;
        Some(
            orientation
                .iter()
                .map(move |&(dx, dy)| Cell::new(placement.x + dx, placement.y + dy)),
        )
    }

    /// The placement that covers exactly `cells`, in any order, or `None` when they are not the
    /// shape of a piece. The placement may be illegal: see [`Rules::check`].
    pub fn placement_covering(&self, cells: &[Cell]) -> Option<Placement> {
        let x = cells.iter().map(|c| c.x).min()?;
        let y = cells.iter().map(|c| c.y).min()?;
        let shape = normalise(cells.iter().map(|c| (c.x, c.y)).collect());
        self.pieces.iter().enumerate().find_map(|(piece, p)| {
            let orientation = p.orientations.iter().position(|o| *o == shape)?;
            Some(Placement {
                piece: piece as u8,
                orientation: orientation as u8,
                x,
                y,
            })
        })
    }

    /// Checks a placement for `player` against the board, without applying it.
    pub fn check(
        &self,
        state: &GameState,
        player: PlayerId,
        placement: Placement,
    ) -> Result<(), MoveError> {
        if state.is_over() {
            return Err(MoveError::GameOver);
        }
        if !self.is_playing(player) {
            return Err(MoveError::NotPlaying);
        }
        let cells = self.cells_of(placement).ok_or(MoveError::UnknownPiece)?;
        if !state.has_piece(player, usize::from(placement.piece)) {
            return Err(MoveError::PieceAlreadyPlaced);
        }

        let start = self.board.start_cells[player.index()];
        let first = !state.has_started(player, self.pieces.len());
        let mut covers_start = false;
        let mut corner_contact = false;
        for cell in cells {
            let index = self.board.index(cell).ok_or(MoveError::OffBoard)?;
            if state.cells[index].is_some() {
                return Err(MoveError::Occupied);
            }
            if let Some(owner) = self.board.start_owner(cell)
                && owner != player
                && !state.has_started(owner, self.pieces.len())
            {
                return Err(MoveError::StartCellReserved);
            }
            covers_start |= cell == start;
            if cell
                .edge_neighbours()
                .into_iter()
                .any(|n| state.owner(&self.board, n) == Some(player))
            {
                return Err(MoveError::TouchesOwnEdge);
            }
            corner_contact |= cell
                .corner_neighbours()
                .into_iter()
                .any(|n| state.owner(&self.board, n) == Some(player));
        }

        if first && !covers_start {
            return Err(MoveError::MustCoverStart);
        }
        if !first && !corner_contact {
            return Err(MoveError::NoCornerContact);
        }
        Ok(())
    }

    /// Every legal placement for `player`, in a fixed order (piece, orientation, y, x).
    pub fn legal_moves_for(&self, state: &GameState, player: PlayerId) -> Vec<Placement> {
        let mut moves = Vec::new();
        self.for_each_legal_move(state, player, |placement| {
            moves.push(placement);
            true
        });
        moves.sort();
        moves.dedup();
        moves
    }

    /// Every legal placement for the player whose turn it is.
    pub fn legal_moves(&self, state: &GameState) -> Vec<Placement> {
        self.legal_moves_for(state, state.current)
    }

    pub fn has_legal_move(&self, state: &GameState, player: PlayerId) -> bool {
        let mut found = false;
        self.for_each_legal_move(state, player, |_| {
            found = true;
            false
        });
        found
    }

    /// The player's remaining pieces that still have at least one legal placement, by index into
    /// [`Rules::pieces`]. Their total size is how many more points the player could still score
    /// if nothing else changed.
    pub fn placeable_pieces(&self, state: &GameState, player: PlayerId) -> Vec<usize> {
        if state.is_over() {
            return Vec::new();
        }
        let anchors = self.growth_cells(state, player);
        (0..self.pieces.len())
            .filter(|&piece| {
                state.has_piece(player, piece)
                    && self.pieces[piece].orientations.iter().enumerate().any(
                        |(orientation, cells)| {
                            anchors.iter().any(|anchor| {
                                cells.iter().any(|&(dx, dy)| {
                                    let placement = Placement {
                                        piece: piece as u8,
                                        orientation: orientation as u8,
                                        x: anchor.x - dx,
                                        y: anchor.y - dy,
                                    };
                                    self.check(state, player, placement).is_ok()
                                })
                            })
                        },
                    )
            })
            .collect()
    }

    /// Calls `visit` with legal placements (possibly repeated) until it returns false. Only
    /// placements touching an anchor are tried: the start cell for a first piece, otherwise the
    /// empty cells diagonal to the player's coral.
    fn for_each_legal_move(
        &self,
        state: &GameState,
        player: PlayerId,
        mut visit: impl FnMut(Placement) -> bool,
    ) {
        if state.is_over() {
            return;
        }
        let anchors = self.growth_cells(state, player);
        for (piece_index, piece) in self.pieces.iter().enumerate() {
            if !state.has_piece(player, piece_index) {
                continue;
            }
            for (orientation_index, orientation) in piece.orientations.iter().enumerate() {
                for &anchor in &anchors {
                    for &(dx, dy) in orientation {
                        let placement = Placement {
                            piece: piece_index as u8,
                            orientation: orientation_index as u8,
                            x: anchor.x - dx,
                            y: anchor.y - dy,
                        };
                        if self.check(state, player, placement).is_ok() && !visit(placement) {
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Where the player's coral can grow next: their start cell before their first piece, then
    /// the empty cells touching their coral at a corner but not along an edge. Every legal
    /// placement covers at least one of them.
    pub fn growth_cells(&self, state: &GameState, player: PlayerId) -> Vec<Cell> {
        if !self.is_playing(player) {
            return Vec::new();
        }
        if !state.has_started(player, self.pieces.len()) {
            return vec![self.board.start_cells[player.index()]];
        }
        self.board
            .cells()
            .filter(|&cell| {
                state.owner(&self.board, cell).is_none()
                    && cell
                        .corner_neighbours()
                        .into_iter()
                        .any(|n| state.owner(&self.board, n) == Some(player))
                    && !cell
                        .edge_neighbours()
                        .into_iter()
                        .any(|n| state.owner(&self.board, n) == Some(player))
            })
            .collect()
    }

    /// How far each cell is from `player`'s next pieces, by board index: 0 on its growth cells,
    /// then one more for each step side to side through cells it could still cover. `None` where
    /// its coral can never get to.
    pub fn distances(&self, state: &GameState, player: PlayerId) -> Vec<Option<u32>> {
        let mut distance = vec![None; self.board.slots()];
        let mut queue = VecDeque::new();
        for cell in self.growth_cells(state, player) {
            if let Some(i) = self.board.index(cell)
                && self.could_cover(state, player, cell)
            {
                distance[i] = Some(0);
                queue.push_back((cell, 0));
            }
        }
        while let Some((cell, steps)) = queue.pop_front() {
            for next in cell.edge_neighbours() {
                if let Some(i) = self.board.index(next)
                    && distance[i].is_none()
                    && self.could_cover(state, player, next)
                {
                    distance[i] = Some(steps + 1);
                    queue.push_back((next, steps + 1));
                }
            }
        }
        distance
    }

    /// For each cell, by board index, the player whose coral is fewest steps from it (see
    /// [`Rules::distances`]). `None` when nobody can reach it or when the closest players tie.
    pub fn territory(&self, state: &GameState) -> Vec<Option<PlayerId>> {
        let all: Vec<(PlayerId, Vec<Option<u32>>)> = self
            .playing_seats()
            .map(|player| (player, self.distances(state, player)))
            .collect();
        (0..self.board.slots())
            .map(|i| {
                let mut best: Option<(PlayerId, u32)> = None;
                let mut tie = false;
                for (player, distance) in &all {
                    let Some(d) = distance[i] else { continue };
                    match best {
                        Some((_, b)) if d > b => {}
                        Some((_, b)) if d == b => tie = true,
                        _ => {
                            best = Some((*player, d));
                            tie = false;
                        }
                    }
                }
                if tie {
                    None
                } else {
                    best.map(|(player, _)| player)
                }
            })
            .collect()
    }

    /// Whether some later piece of `player` could still cover `cell`: it is free, it is not
    /// another player's unused start cell, and it does not touch `player`'s coral side by side.
    fn could_cover(&self, state: &GameState, player: PlayerId, cell: Cell) -> bool {
        state.owner(&self.board, cell).is_none()
            && !self.board.start_owner(cell).is_some_and(|owner| {
                owner != player && !state.has_started(owner, self.pieces.len())
            })
            && !cell
                .edge_neighbours()
                .into_iter()
                .any(|n| state.owner(&self.board, n) == Some(player))
    }

    /// Plays `mv` for the player whose turn it is and returns the new state. The turn then passes
    /// to the next player, and the game ends when nobody can place or nobody has placed for the
    /// configured number of full rounds.
    pub fn apply(&self, state: &GameState, mv: Move) -> Result<GameState, MoveError> {
        if state.is_over() {
            return Err(MoveError::GameOver);
        }
        let player = state.current;
        let mut next = state.clone();
        match mv {
            Move::Place(placement) => {
                self.check(state, player, placement)?;
                for cell in self.cells_of(placement).expect("checked above") {
                    let index = self.board.index(cell).expect("checked above");
                    next.cells[index] = Some(player);
                }
                next.remaining[player.index()] &= !(1 << placement.piece);
                next.idle_turns = 0;
            }
            Move::Pass => next.idle_turns += 1,
        }
        next.history.push((player, mv));
        next.turn += 1;
        next.current = self.next_playing(player);

        let seats = self.playing_seats().count() as u32;
        if next.idle_turns >= self.config.stall_rounds * seats {
            next.ending = Some(Ending::Stalled);
        } else if !self.playing_seats().any(|p| self.has_legal_move(&next, p)) {
            next.ending = Some(Ending::NoMovesLeft);
        }
        Ok(next)
    }

    pub fn is_playing(&self, player: PlayerId) -> bool {
        self.board.playing[player.index()]
    }

    /// The seats taking part, in turn order.
    pub fn playing_seats(&self) -> impl Iterator<Item = PlayerId> + '_ {
        PlayerId::ALL.into_iter().filter(|&p| self.is_playing(p))
    }

    /// The first playing seat after `player` in turn order.
    fn next_playing(&self, player: PlayerId) -> PlayerId {
        let mut next = player.next();
        while !self.is_playing(next) && next != player {
            next = next.next();
        }
        next
    }

    /// Each player's score in `state`: the number of board cells covered by their coral, plus the
    /// pearl bonus for every pearl they cover.
    pub fn scores(&self, state: &GameState) -> [u32; PLAYERS] {
        let mut scores = [0; PLAYERS];
        for owner in state.cells.iter().flatten() {
            scores[owner.index()] += 1;
        }
        for &pearl in &self.board.pearls {
            if let Some(owner) = state.owner(&self.board, pearl) {
                scores[owner.index()] += self.config.pearl_points;
            }
        }
        scores
    }

    /// Pieces the player still holds, by index into [`Rules::pieces`].
    pub fn remaining_pieces(&self, state: &GameState, player: PlayerId) -> Vec<usize> {
        (0..self.pieces.len())
            .filter(|&i| state.has_piece(player, i))
            .collect()
    }

    /// A plain-text picture of the board, for logs and debugging. Rows top to bottom; `N E S W`
    /// for each player's coral, `.` for empty cells, lower-case letters for unused start cells, `#`
    /// for rocks and `o` for uncovered pearls.
    pub fn render(&self, state: &GameState) -> String {
        let mut text = String::new();
        let w = self.board.width as i8;
        for y in 0..w {
            for x in 0..w {
                let cell = Cell::new(x, y);
                let symbol = if self.board.is_rock(cell) {
                    '#'
                } else if !self.board.contains(cell) {
                    ' '
                } else if let Some(owner) = state.owner(&self.board, cell) {
                    ['N', 'E', 'S', 'W'][owner.index()]
                } else if self.board.is_pearl(cell) {
                    'o'
                } else if let Some(owner) = self.board.start_owner(cell) {
                    ['n', 'e', 's', 'w'][owner.index()]
                } else {
                    '.'
                };
                text.push(symbol);
                text.push(' ');
            }
            text.truncate(text.trim_end().len());
            text.push('\n');
        }
        text
    }
}
