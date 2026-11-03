use crate::piece::{PieceDef, standard_pieces};

pub const PLAYERS: usize = 4;

/// One of the four players, named after the side of the board they start from. Turns go
/// clockwise: North, East, South, West.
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
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self::with_start(StartLayout::Center)
    }
}

impl RulesConfig {
    pub fn with_start(start: StartLayout) -> Self {
        Self {
            width: 12,
            radius: 6.0,
            start,
            pieces: standard_pieces(),
            stall_rounds: 3,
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

        // North's start cell; the others are the same cell turned a quarter clockwise each time,
        // so every seat is in the same position.
        let w = width as i8;
        let north = match config.start {
            StartLayout::Center => Cell::new(w / 2 - 1, w / 2 - 3),
            StartLayout::Edge => Cell::new(w / 2 - 1, 0),
        };
        let mut start_cells = [north; PLAYERS];
        for i in 1..PLAYERS {
            start_cells[i] = rotate_clockwise(start_cells[i - 1], width);
        }

        Self {
            width,
            on_board,
            start_cells,
        }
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

    pub fn start_owner(&self, cell: Cell) -> Option<PlayerId> {
        PlayerId::ALL
            .into_iter()
            .find(|p| self.start_cells[p.index()] == cell)
    }
}

/// The cell a quarter turn clockwise around the centre of a `width`-wide grid.
pub fn rotate_clockwise(cell: Cell, width: u8) -> Cell {
    Cell::new(width as i8 - 1 - cell.y, cell.x)
}
