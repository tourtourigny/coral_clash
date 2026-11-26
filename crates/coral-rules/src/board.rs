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
    /// Cells inside the reef that nobody can cover.
    pub rocks: Vec<Cell>,
    /// Cells worth `pearl_points` extra to whoever covers them.
    pub pearls: Vec<Cell>,
    pub pearl_points: u32,
}

/// The standard game: the 15-wide garden reef with rocks and pearls ([`RulesConfig::garden_wide`]).
impl Default for RulesConfig {
    fn default() -> Self {
        Self::garden_wide()
    }
}

impl RulesConfig {
    /// The 12-wide reef with diagonal starts and no rocks or pearls: the first standard layout,
    /// on which the level 1 to 5 bots were tuned.
    pub fn plain() -> Self {
        Self::with_start(StartLayout::Diagonal)
    }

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
            rocks: Vec::new(),
            pearls: Vec::new(),
            pearl_points: 3,
        }
    }

    /// The 13-wide reef with rocks and pearls, laid out the same way from every corner: the
    /// layout is mirrored across both axes. A rock sits in the centre, short rock walls separate
    /// neighbouring corners, one rock sits on each diagonal, and eight pearls ring the middle.
    pub fn garden() -> Self {
        let width = 13;
        Self {
            rocks: mirrored(width, &[(6, 6), (6, 1), (6, 2), (1, 6), (2, 6), (4, 4)]),
            pearls: mirrored(width, &[(6, 4), (4, 6), (5, 5)]),
            ..Self::sized(width, StartLayout::Diagonal)
        }
    }

    /// The garden layout on a 14-wide reef. With an even width the mirror axes run between two
    /// columns, so the centre rock becomes a 2 by 2 block, the walls between neighbouring corners
    /// become two cells thick, and the pearl ring has 12 pearls instead of 8.
    pub fn garden_xl() -> Self {
        let width = 14;
        Self {
            rocks: mirrored(width, &[(6, 6), (6, 1), (6, 2), (1, 6), (2, 6), (4, 4)]),
            pearls: mirrored(width, &[(6, 4), (4, 6), (5, 5)]),
            ..Self::sized(width, StartLayout::Diagonal)
        }
    }

    /// The garden on a 15-wide reef, the standard game. With an odd width the mirror axes run
    /// through the middle row and column again: a rock cross sits in the centre, two-rock walls
    /// separate neighbouring corners, one rock sits on each diagonal, and 12 pearls ring the
    /// middle. 17 rocks and 160 playable cells.
    pub fn garden_wide() -> Self {
        let width = 15;
        Self {
            rocks: mirrored(
                width,
                &[
                    (7, 7),
                    (6, 7),
                    (7, 6),
                    (7, 1),
                    (7, 2),
                    (1, 7),
                    (2, 7),
                    (4, 4),
                ],
            ),
            pearls: mirrored(width, &[(7, 4), (4, 7), (6, 5), (5, 6)]),
            ..Self::sized(width, StartLayout::Diagonal)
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

/// `cells` mirrored across both axes of a `width`-wide board, without duplicates.
pub fn mirrored(width: u8, cells: &[(i8, i8)]) -> Vec<Cell> {
    let last = width as i8 - 1;
    let mut all: Vec<Cell> = cells
        .iter()
        .flat_map(|&(x, y)| {
            [
                Cell::new(x, y),
                Cell::new(last - x, y),
                Cell::new(x, last - y),
                Cell::new(last - x, last - y),
            ]
        })
        .collect();
    all.sort();
    all.dedup();
    all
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
    /// Unplayable cells inside the reef.
    pub rocks: Vec<Cell>,
    pub pearls: Vec<Cell>,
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
        let slot = |cell: Cell| cell.y as usize * usize::from(width) + cell.x as usize;
        for &rock in &config.rocks {
            assert!(on_board[slot(rock)], "rock {rock:?} is outside the reef");
            on_board[slot(rock)] = false;
        }
        for &pearl in &config.pearls {
            assert!(
                on_board[slot(pearl)],
                "pearl {pearl:?} is not on a playable cell"
            );
        }

        let mut board = Self {
            width,
            on_board,
            start_cells: [Cell::new(0, 0); PLAYERS],
            playing: config.seats,
            rocks: config.rocks.clone(),
            pearls: config.pearls.clone(),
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
        assert!(
            !board.rocks.contains(&first),
            "a start cell is under a rock"
        );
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

    pub fn is_rock(&self, cell: Cell) -> bool {
        self.rocks.contains(&cell)
    }

    pub fn is_pearl(&self, cell: Cell) -> bool {
        self.pearls.contains(&cell)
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
