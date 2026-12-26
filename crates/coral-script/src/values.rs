//! Turns engine values into the Python objects bots see. Game objects are namedtuples, so bots
//! read fields as attributes and cannot change them.

use coral_rules::{Cell, GameState, PLAYERS, Placement, PlayerId, Rules};
use monty_types::MontyObject;

use crate::Seat;

fn named<const N: usize>(type_name: &str, fields: [(&str, MontyObject); N]) -> MontyObject {
    let (names, values): (Vec<&str>, Vec<MontyObject>) = fields.into_iter().unzip();
    MontyObject::named_tuple(type_name, names, values)
}

fn int(value: impl Into<i64>) -> MontyObject {
    MontyObject::int(value.into())
}

fn cell(cell: Cell) -> MontyObject {
    MontyObject::tuple([int(cell.x), int(cell.y)])
}

pub fn cells(cells: &[Cell]) -> MontyObject {
    MontyObject::list(cells.iter().map(|&c| cell(c)))
}

/// `state`: whose turn it is, the players, and the handle the game functions use.
pub fn state(
    rules: &Rules,
    state: &GameState,
    id: usize,
    me: PlayerId,
    seats: Option<&[Seat; PLAYERS]>,
    memory: Option<MontyObject>,
) -> MontyObject {
    let scores = rules.scores(state);
    let players = PlayerId::ALL.map(|seat| {
        let shown = seats.map(|s| s[seat.index()].clone());
        named(
            "Player",
            [
                ("player", int(seat.0)),
                ("seat", int(seat.0)),
                (
                    "name",
                    shown
                        .as_ref()
                        .map_or_else(MontyObject::none, |s| MontyObject::string(s.name.clone())),
                ),
                (
                    "color",
                    shown
                        .as_ref()
                        .map_or_else(MontyObject::none, |s| MontyObject::string(s.hex_color())),
                ),
                ("score", int(scores[seat.index()])),
                (
                    "remaining",
                    MontyObject::list(
                        rules
                            .remaining_pieces(state, seat)
                            .into_iter()
                            .map(|i| MontyObject::string(rules.pieces[i].name.clone())),
                    ),
                ),
            ],
        )
    });
    named(
        "State",
        [
            ("id", int(id as i64)),
            ("me", int(me.0)),
            ("turn", int(state.current.0)),
            ("turn_number", int(state.turn)),
            ("over", MontyObject::bool(state.is_over())),
            ("players", MontyObject::list(players)),
            ("memory", memory.unwrap_or_else(MontyObject::none)),
        ],
    )
}

pub fn board(rules: &Rules, state: &GameState) -> MontyObject {
    let width = rules.board.width as i8;
    MontyObject::list((0..width).map(|y| {
        MontyObject::list((0..width).map(|x| {
            let cell = Cell::new(x, y);
            if rules.board.is_rock(cell) {
                int(-2)
            } else if !rules.board.contains(cell) {
                int(-1)
            } else {
                match state.owner(&rules.board, cell) {
                    Some(p) => int(p.0),
                    None if rules.board.is_pearl(cell) => int(-3),
                    None => MontyObject::none(),
                }
            }
        }))
    }))
}

/// One value per cell, as rows like `board`: `None` for cells off the reef and rocks.
pub fn grid(rules: &Rules, value: impl Fn(usize) -> Option<i64>) -> MontyObject {
    let width = rules.board.width as i8;
    MontyObject::list((0..width).map(|y| {
        MontyObject::list((0..width).map(|x| {
            rules
                .board
                .index(Cell::new(x, y))
                .and_then(&value)
                .map_or_else(MontyObject::none, int)
        }))
    }))
}

pub fn scores(rules: &Rules, state: &GameState) -> MontyObject {
    MontyObject::list(rules.scores(state).map(int))
}

pub fn moves(rules: &Rules, moves: &[Placement]) -> MontyObject {
    MontyObject::list(moves.iter().map(|&placement| a_move(rules, placement)))
}

pub fn a_move(rules: &Rules, placement: Placement) -> MontyObject {
    let piece = &rules.pieces[usize::from(placement.piece)];
    let covered: Vec<Cell> = rules.cells_of(placement).expect("legal").collect();
    let pearls = covered.iter().filter(|&&c| rules.board.is_pearl(c)).count() as u32;
    named(
        "Move",
        [
            ("piece", MontyObject::string(piece.name.clone())),
            ("orientation", int(placement.orientation)),
            ("x", int(placement.x)),
            ("y", int(placement.y)),
            ("size", int(piece.size as i64)),
            (
                "points",
                int(piece.size as i64 + i64::from(pearls * rules.config.pearl_points)),
            ),
            ("cells", cells(&covered)),
        ],
    )
}

/// `ROCKS`, `PEARLS` and `PEARL_POINTS`: the fixed layout of the reef.
pub fn layout(rules: &Rules) -> MontyObject {
    MontyObject::tuple([
        cells(&rules.board.rocks),
        cells(&rules.board.pearls),
        int(rules.config.pearl_points),
    ])
}

/// `PIECES`: every piece by name, with its size and cells as listed in the rules.
pub fn pieces(rules: &Rules) -> MontyObject {
    MontyObject::dict(rules.pieces.iter().map(|piece| {
        (
            MontyObject::string(piece.name.clone()),
            named(
                "Piece",
                [
                    ("name", MontyObject::string(piece.name.clone())),
                    ("size", int(piece.size as i64)),
                    ("orientations", int(piece.orientations.len() as i64)),
                    (
                        "cells",
                        MontyObject::list(
                            piece.orientations[0]
                                .iter()
                                .map(|&(x, y)| MontyObject::tuple([int(x), int(y)])),
                        ),
                    ),
                ],
            ),
        )
    }))
}
