//! Turn-based rules engine for Coral Clash.
//!
//! Four players grow coral on a circular board. Each player's first piece covers their start
//! cell; every later piece must touch the player's own coral at a corner but never along an edge.
//! A player may always pass. The game ends when nobody can place a piece, or after three full
//! rounds without a placement. A player's score is the number of cells their coral covers.
//!
//! The engine has no randomness: the same moves always give the same game. [`GameState`] is a
//! cheap-to-copy value, so bots can look ahead with [`Rules::apply`].

mod board;
mod piece;
mod rules;

pub use board::{
    Board, Cell, PLAYERS, PlayerId, RulesConfig, StartLayout, mirrored, rotate_clockwise,
};
pub use piece::{Piece, PieceDef, standard_pieces};
pub use rules::{Ending, GameState, Move, MoveError, Placement, Rules};
