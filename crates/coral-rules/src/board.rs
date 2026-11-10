use crate::piece::{PieceDef, standard_pieces};

pub const PLAYERS: usize = 4;

/// One of the four players. Turns go clockwise from player 0, whose start cell is at the top (or
/// top-left for diagonal starts): North, East, South, West.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlayerId(pub u8);

impl PlayerId {
    pub const ALL: [PlayerId; PLAYERS] = [PlayerId(0), PlayerId(1), PlayerId(2), PlayerId(3)];

    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    pub fn next(self) -> PlayerId {
        PlayerId((self.0 + 1) % PLAYERS as u8)
    }

    pub fn seat(self) -> &'static str {
        ["north", "east", "south", "west"][self.index()]
    }
}

/// Where the players' first pieces must go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartLayout {
    /// Four start cells around the middle of the board, one towards each side.
    Center,
    /// One start cell on the rim of the board at the middle of each side.
    Edge,
    /// One start cell on the rim of the board on each diagonal, between two sides.
    Diagonal,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RulesConfig {
    /// Cells across the board's bounding square.
    pub width: u8,
    /// A cell is on the board when its centre lies within this distance of the board's centre.
    pub radius: f32,
    pub start: StartLayout,
    /// The pieces each player starts with.
    pub pieces: Vec<PieceDef>,
    /// The game ends after this many full rounds in which nobody placed a piece.
    pub stall_rounds: u32,
    /// Which seats take part. A seat that does not play is skipped in turn order and its start
    /// cell is free for anyone.
    pub seats: [bool; PLAYERS],
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self::with_start(StartLayout::Diagonal)
    }
}

impl RulesConfig {
    pub fn with_start(start: StartLayout) -> Self {
        Self::sized(12, start)
    }

    /// A round board `width` cells across, with the standard pieces.
    pub fn sized(width: u8, start: StartLayout) -> Self {
        Self {
            width,
            radius: f32::from(width) / 2.0,
            start,
            pieces: standard_pieces(),
            stall_rounds: 3,
            seats: [true; PLAYERS],
        }
    }

    /// A two-player game on a round board `width` cells across: seats 0 and 2 play, starting on
    /// opposite ends of a diagonal.
    pub fn two_player(width: u8) -> Self {
        Self {
            seats: [true, false, true, false],
            ..Self::sized(width, StartLayout::Diagonal)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub x: i8,
    pub y: i8,
}

impl Cell {
    pub const fn new(x: i8, y: i8) -> Self {
        Self { x, y }
    }

    pub fn offset(self, dx: i8, dy: i8) -> Cell {
        Cell::new(self.x + dx, self.y + dy)
    }

    pub fn edge_neighbours(self) -> [Cell; 4] {
        [
            self.offset(1, 0),
            self.offset(-1, 0),
            self.offset(0, 1),
            self.offset(0, -1),
        ]
    }

    pub fn corner_neighbours(self) -> [Cell; 4] {
        [
            self.offset(1, 1),
            self.offset(-1, 1),
            self.offset(1, -1),
            self.offset(-1, -1),
        ]
    }
}

/// The shape of the playing area: a circle of cells within a square grid.
#[derive(Clone, Debug)]
pub struct Board {
    pub width: u8,
    on_board: Vec<bool>,
    /// The cell each player's first piece must cover, by [`PlayerId::index`].
    pub start_cells: [Cell; PLAYERS],
    /// Which seats take part, by [`PlayerId::index`].
    pub playing: [bool; PLAYERS],
}

impl Board {
    pub fn new(config: &RulesConfig) -> Self {
        let width = config.width;
        let centre = (f32::from(width) - 1.0) / 2.0;
        let mut on_board = vec![false; usize::from(width) * usize::from(width)];
        for y in 0..width {
            for x in 0..width {
                let dx = f32::from(x) - centre;
                let dy = f32::from(y) - centre;
                on_board[usize::from(y) * usize::from(width) + usize::from(x)] =
                    dx * dx + dy * dy <= config.radius * config.radius;
            }
        }

        let mut board = Self {
            width,
            on_board,
            start_cells: [Cell::new(0, 0); PLAYERS],
            playing: config.seats,
        };

        // The first player's start cell; the others are the same cell turned a quarter clockwise
        // each time, so every seat is in the same position.
        let middle = (width as i8 - 1) / 2;
        let first = match config.start {
            StartLayout::Center => Cell::new(middle, middle - 2),
            StartLayout::Edge => (0..width as i8)
                .map(|y| Cell::new(middle, y))
                .find(|&cell| board.contains(cell))
                .expect("the middle column is on the board"),
            StartLayout::Diagonal => (0..width as i8)
                .map(|k| Cell::new(k, k))
                .find(|&cell| board.contains(cell))
                .expect("the diagonal crosses the board"),
        };
        board.start_cells[0] = first;
        for i in 1..PLAYERS {
            board.start_cells[i] = rotate_clockwise(board.start_cells[i - 1], width);
        }
        board
    }

    pub fn index(&self, cell: Cell) -> Option<usize> {
        let w = self.width as i8;
        if cell.x < 0 || cell.y < 0 || cell.x >= w || cell.y >= w {
            return None;
        }
        let index = cell.y as usize * usize::from(self.width) + cell.x as usize;
        self.on_board[index].then_some(index)
    }

    pub fn contains(&self, cell: Cell) -> bool {
        self.index(cell).is_some()
    }

    pub fn cell_at(&self, index: usize) -> Cell {
        let w = usize::from(self.width);
        Cell::new((index % w) as i8, (index / w) as i8)
    }

    /// Every playable cell, row by row.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        (0..self.on_board.len())
            .filter(|&i| self.on_board[i])
            .map(|i| self.cell_at(i))
    }

    pub fn slots(&self) -> usize {
        self.on_board.len()
    }

    /// The playing seat whose start cell this is.
    pub fn start_owner(&self, cell: Cell) -> Option<PlayerId> {
        PlayerId::ALL
            .into_iter()
            .find(|p| self.playing[p.index()] && self.start_cells[p.index()] == cell)
    }
}

/// The cell a quarter turn clockwise around the centre of a `width`-wide grid.
pub fn rotate_clockwise(cell: Cell, width: u8) -> Cell {
    Cell::new(width as i8 - 1 - cell.y, cell.x)
}
