#![allow(dead_code)]

//! Simple bots shared by the experiment examples.

use coral_rules::{GameState, Move, PlayerId, Rules};

#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bot {
    /// Any legal move.
    Random,
    /// The best move by [`position_value`] right after playing it.
    Greedy,
    /// Takes the greedy bot's best few moves, lets the next three players answer greedily, and
    /// keeps the move that leaves the best position.
    Expert,
}

/// How good `state` is for `me`: covered cells first, then room to grow, minus opponents' room.
pub fn position_value(rules: &Rules, state: &GameState, me: PlayerId) -> f64 {
    let covered = f64::from(rules.scores(state)[me.index()]);
    let mine = rules.growth_cells(state, me).len() as f64;
    let theirs: f64 = PlayerId::ALL
        .into_iter()
        .filter(|&p| p != me)
        .map(|p| rules.growth_cells(state, p).len() as f64)
        .sum();
    4.0 * covered + mine - 0.5 * theirs
}

/// The legal moves ranked by [`position_value`] after each, best first, with a little noise so
/// equal moves are not always resolved the same way.
fn ranked(rules: &Rules, state: &GameState, rng: &mut Rng) -> Vec<(f64, Move)> {
    let me = state.current;
    let mut ranked: Vec<(f64, Move)> = rules
        .legal_moves(state)
        .into_iter()
        .map(|placement| {
            let mv = Move::Place(placement);
            let after = rules.apply(state, mv).expect("legal");
            (position_value(rules, &after, me) + rng.unit() * 0.5, mv)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    ranked
}

const EXPERT_CANDIDATES: usize = 6;

pub fn choose(rules: &Rules, state: &GameState, bot: Bot, rng: &mut Rng) -> Move {
    match bot {
        Bot::Random => {
            let moves = rules.legal_moves(state);
            if moves.is_empty() {
                Move::Pass
            } else {
                Move::Place(moves[rng.below(moves.len())])
            }
        }
        Bot::Greedy => ranked(rules, state, rng)
            .first()
            .map_or(Move::Pass, |&(_, mv)| mv),
        Bot::Expert => {
            let me = state.current;
            let mut best = None;
            let mut best_value = f64::MIN;
            for &(_, mv) in ranked(rules, state, rng).iter().take(EXPERT_CANDIDATES) {
                let mut future = rules.apply(state, mv).expect("legal");
                for _ in 0..3 {
                    if future.is_over() {
                        break;
                    }
                    let reply = ranked(rules, &future, rng)
                        .first()
                        .map_or(Move::Pass, |&(_, reply)| reply);
                    future = rules.apply(&future, reply).expect("legal");
                }
                let value = position_value(rules, &future, me);
                if value > best_value {
                    best_value = value;
                    best = Some(mv);
                }
            }
            best.unwrap_or(Move::Pass)
        }
    }
}
