/// A piece shape as it appears in the rules, before rotations and mirror images.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceDef {
    pub name: String,
    /// Cells as (x, y) offsets. Any position; shapes are normalised when the rules are built.
    pub cells: Vec<(i8, i8)>,
}

impl PieceDef {
    pub fn new(name: &str, cells: &[(i8, i8)]) -> Self {
        Self {
            name: name.to_string(),
            cells: cells.to_vec(),
        }
    }

    pub fn size(&self) -> usize {
        self.cells.len()
    }
}

/// The standard coral set every player starts with: 11 pieces, 39 cells.
pub fn standard_pieces() -> Vec<PieceDef> {
    vec![
        PieceDef::new("polyp", &[(0, 0)]),
        PieceDef::new("bud", &[(0, 0), (1, 0)]),
        PieceDef::new("rod", &[(0, 0), (1, 0), (2, 0)]),
        PieceDef::new("elbow", &[(0, 0), (0, 1), (1, 1)]),
        PieceDef::new("staghorn", &[(0, 0), (1, 0), (2, 0), (3, 0)]),
        PieceDef::new("hook", &[(0, 0), (0, 1), (0, 2), (1, 2)]),
        PieceDef::new("fan", &[(0, 0), (1, 0), (2, 0), (1, 1)]),
        PieceDef::new("wave", &[(1, 0), (2, 0), (0, 1), (1, 1)]),
        PieceDef::new("boulder", &[(0, 0), (1, 0), (0, 1), (1, 1)]),
        PieceDef::new("plume", &[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)]),
        PieceDef::new("star", &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)]),
    ]
}

/// A piece with every distinct way it can be laid on the board.
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: String,
    pub size: usize,
    /// Distinct rotations and mirror images, each shifted so its smallest x and y are 0 and with
    /// its cells sorted by (y, x). A placement's (x, y) is where that (0, 0) lands.
    pub orientations: Vec<Vec<(i8, i8)>>,
}

impl Piece {
    pub fn new(def: &PieceDef) -> Self {
        let mut orientations: Vec<Vec<(i8, i8)>> = Vec::new();
        for mirror in [false, true] {
            for turns in 0..4 {
                let cells: Vec<(i8, i8)> = def
                    .cells
                    .iter()
                    .map(|&(x, y)| {
                        let (mut x, mut y) = if mirror { (-x, y) } else { (x, y) };
                        for _ in 0..turns {
                            (x, y) = (-y, x);
                        }
                        (x, y)
                    })
                    .collect();
                let normalised = normalise(cells);
                if !orientations.contains(&normalised) {
                    orientations.push(normalised);
                }
            }
        }
        Self {
            name: def.name.clone(),
            size: def.cells.len(),
            orientations,
        }
    }
}

pub(crate) fn normalise(mut cells: Vec<(i8, i8)>) -> Vec<(i8, i8)> {
    let min_x = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let min_y = cells.iter().map(|c| c.1).min().unwrap_or(0);
    for cell in &mut cells {
        cell.0 -= min_x;
        cell.1 -= min_y;
    }
    cells.sort_by_key(|&(x, y)| (y, x));
    cells
}
