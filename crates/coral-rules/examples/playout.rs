//! Plays games with random legal moves and prints statistics for both start layouts.
//!
//! ```text
//! cargo run --release -p coral-rules --example playout -- [GAMES]
//! ```

use std::time::Instant;

use coral_rules::{Ending, Move, PLAYERS, Rules, RulesConfig, StartLayout};

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % bound as u64) as usize
    }
}

fn main() {
    let games: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);

    for layout in [StartLayout::Center, StartLayout::Edge] {
        let rules = Rules::new(RulesConfig::with_start(layout));
        let full: u32 = rules.pieces.iter().map(|p| p.size as u32).sum();
        let mut rng = Rng(7);
        let mut totals = [0u64; PLAYERS];
        let mut best = 0;
        let mut turns = 0u64;
        let mut stalled = 0;
        let mut perfect = 0;
        let mut most_moves = 0;
        let mut example = None;
        let started = Instant::now();

        for game in 0..games {
            let mut state = rules.initial_state();
            while !state.is_over() {
                let moves = rules.legal_moves(&state);
                most_moves = most_moves.max(moves.len());
                let mv = if moves.is_empty() {
                    Move::Pass
                } else {
                    Move::Place(moves[rng.below(moves.len())])
                };
                state = rules.apply(&state, mv).expect("legal moves apply");
            }
            let scores = rules.scores(&state);
            for (total, score) in totals.iter_mut().zip(scores) {
                *total += u64::from(score);
                best = best.max(score);
                perfect += usize::from(score == full);
            }
            turns += u64::from(state.turn);
            stalled += usize::from(state.ending == Some(Ending::Stalled));
            if game == 0 {
                example = Some((rules.render(&state), scores));
            }
        }

        let elapsed = started.elapsed();
        println!("== {layout:?} start, {games} random games");
        if let Some((board, scores)) = example {
            println!("first game, scores N E S W = {scores:?}");
            print!("{board}");
        }
        let covered: u64 = totals.iter().sum();
        println!(
            "board {} cells, pieces {} cells per player | average score per seat {:?} | \
             board filled {:.0}%",
            rules.board.cells().count(),
            full,
            totals.map(|t| t as f64 / games as f64),
            100.0 * covered as f64 / (games * rules.board.cells().count()) as f64
        );
        println!(
            "best {best}, perfect scores {perfect}, ended by stall {stalled}, average turns {:.1}, \
             most legal moves at once {most_moves}, {:.2} ms per game\n",
            turns as f64 / games as f64,
            elapsed.as_secs_f64() * 1000.0 / games as f64
        );
    }
}
