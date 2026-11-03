//! Measures game balance across board sizes and start layouts.
//!
//! For each variant and each bot type (random, greedy) it plays:
//! - `equal`: four bots of the same type, reporting score and wins by seat;
//! - `absent`: one seat never plays;
//! - `half`: one seat skips half of its turns at random.
//!
//! The weak seat rotates around the table and results are reported relative to it: the player
//! after it, opposite it, and before it.
//!
//! ```text
//! cargo run --release -p coral-rules --example balance -- [GAMES]
//! ```

use std::fmt::Write;

use coral_rules::{Ending, GameState, Move, PLAYERS, PlayerId, Rules, RulesConfig, StartLayout};

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Bot {
    Random,
    /// Prefers big pieces, keeping its own growth cells open and closing opponents'.
    Greedy,
}

#[derive(Clone, Copy, PartialEq)]
enum Handicap {
    None,
    Absent,
    Half,
}

fn choose(rules: &Rules, state: &GameState, bot: Bot, rng: &mut Rng) -> Move {
    let moves = rules.legal_moves(state);
    if moves.is_empty() {
        return Move::Pass;
    }
    match bot {
        Bot::Random => Move::Place(moves[rng.below(moves.len())]),
        Bot::Greedy => {
            let me = state.current;
            let mut best = moves[0];
            let mut best_value = f64::MIN;
            for &placement in &moves {
                let after = rules.apply(state, Move::Place(placement)).expect("legal");
                let size = rules.pieces[usize::from(placement.piece)].size as f64;
                let mine = rules.growth_cells(&after, me).len() as f64;
                let theirs: f64 = PlayerId::ALL
                    .into_iter()
                    .filter(|&p| p != me)
                    .map(|p| rules.growth_cells(&after, p).len() as f64)
                    .sum();
                let value = 4.0 * size + mine - 0.5 * theirs + rng.unit() * 0.5;
                if value > best_value {
                    best_value = value;
                    best = placement;
                }
            }
            Move::Place(best)
        }
    }
}

struct GameResult {
    scores: [u32; PLAYERS],
    stalled: bool,
    turns: u32,
}

fn play(rules: &Rules, bot: Bot, handicap: Handicap, weak: PlayerId, seed: u64) -> GameResult {
    let mut rng = Rng(seed);
    let mut state = rules.initial_state();
    while !state.is_over() {
        let skip = state.current == weak
            && match handicap {
                Handicap::None => false,
                Handicap::Absent => true,
                Handicap::Half => rng.below(2) == 0,
            };
        let mv = if skip {
            Move::Pass
        } else {
            choose(rules, &state, bot, &mut rng)
        };
        state = rules.apply(&state, mv).expect("legal");
    }
    GameResult {
        scores: rules.scores(&state),
        stalled: state.ending == Some(Ending::Stalled),
        turns: state.turn,
    }
}

/// Totals over many games, indexed by position relative to the weak seat (0 = the weak seat
/// itself, 1 = after it, 2 = opposite, 3 = before it). With no handicap, seat 0 is North.
#[derive(Default)]
struct Tally {
    games: u32,
    score: [f64; PLAYERS],
    wins: [f64; PLAYERS],
    perfect: u32,
    stalled: u32,
    turns: f64,
    filled: f64,
}

impl Tally {
    fn add(&mut self, result: &GameResult, weak: PlayerId, full: u32, cells: usize) {
        let best = *result.scores.iter().max().unwrap();
        let winners = result.scores.iter().filter(|&&s| s == best).count() as f64;
        for player in PlayerId::ALL {
            let position = (player.index() + PLAYERS - weak.index()) % PLAYERS;
            let score = result.scores[player.index()];
            self.score[position] += f64::from(score);
            if score == best {
                self.wins[position] += 1.0 / winners;
            }
            self.perfect += u32::from(score == full);
        }
        self.games += 1;
        self.stalled += u32::from(result.stalled);
        self.turns += f64::from(result.turns);
        self.filled += f64::from(result.scores.iter().sum::<u32>()) / cells as f64;
    }

    fn avg(&self, position: usize) -> f64 {
        self.score[position] / f64::from(self.games)
    }

    fn win(&self, position: usize) -> f64 {
        100.0 * self.wins[position] / f64::from(self.games)
    }
}

struct Variant {
    name: String,
    width: u8,
    start: StartLayout,
}

fn run(variant: &Variant, bot: Bot, handicap: Handicap, games: u32) -> Tally {
    let rules = Rules::new(RulesConfig::sized(variant.width, variant.start));
    let full: u32 = rules.pieces.iter().map(|p| p.size as u32).sum();
    let cells = rules.board.cells().count();
    let mut tally = Tally::default();
    for game in 0..games {
        let weak = if handicap == Handicap::None {
            PlayerId(0)
        } else {
            PlayerId((game % PLAYERS as u32) as u8)
        };
        let result = play(&rules, bot, handicap, weak, u64::from(game) * 7919 + 1);
        tally.add(&result, weak, full, cells);
    }
    tally
}

fn main() {
    let games: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(400);

    let mut variants = Vec::new();
    for (width, size) in [(12u8, "regular"), (13, "large")] {
        for (start, label) in [
            (StartLayout::Edge, "edge"),
            (StartLayout::Diagonal, "diagonal"),
            (StartLayout::Center, "centre"),
        ] {
            variants.push(Variant {
                name: format!("{size} {width}w {label}"),
                width,
                start,
            });
        }
    }
    for (start, label) in [
        (StartLayout::Edge, "edge"),
        (StartLayout::Diagonal, "diagonal"),
    ] {
        variants.push(Variant {
            name: format!("ref 14w {label}"),
            width: 14,
            start,
        });
    }

    for (bot, bot_name) in [(Bot::Random, "RANDOM"), (Bot::Greedy, "GREEDY")] {
        let results: Vec<(String, Tally, Tally, Tally)> = std::thread::scope(|scope| {
            let handles: Vec<_> = variants
                .iter()
                .map(|variant| {
                    scope.spawn(move || {
                        (
                            variant.name.clone(),
                            run(variant, bot, Handicap::None, games),
                            run(variant, bot, Handicap::Absent, games),
                            run(variant, bot, Handicap::Half, games),
                        )
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });

        let mut out = String::new();
        let _ = writeln!(out, "\n=== {bot_name} bots, {games} games per cell ===");
        let _ = writeln!(
            out,
            "{:<20} | EQUAL: score N E S W          win% N E S W        fill stall perf turns",
            "variant"
        );
        for (name, equal, _, _) in &results {
            let _ = writeln!(
                out,
                "{name:<20} | {:5.1} {:5.1} {:5.1} {:5.1}   {:4.0} {:4.0} {:4.0} {:4.0}   {:4.0}% {:5} {:4} {:5.1}",
                equal.avg(0),
                equal.avg(1),
                equal.avg(2),
                equal.avg(3),
                equal.win(0),
                equal.win(1),
                equal.win(2),
                equal.win(3),
                100.0 * equal.filled / f64::from(equal.games),
                equal.stalled,
                equal.perfect,
                equal.turns / f64::from(equal.games),
            );
        }
        let _ = writeln!(
            out,
            "{:<20} | ONE ABSENT: score after opp before   win% after opp before  perf",
            "variant"
        );
        for (name, _, absent, _) in &results {
            let _ = writeln!(
                out,
                "{name:<20} |       {:5.1} {:5.1} {:5.1}         {:4.0} {:4.0} {:4.0}   {:4}",
                absent.avg(1),
                absent.avg(2),
                absent.avg(3),
                absent.win(1),
                absent.win(2),
                absent.win(3),
                absent.perfect,
            );
        }
        let _ = writeln!(
            out,
            "{:<20} | ONE HALF: score half after opp before   win% half after opp before",
            "variant"
        );
        for (name, _, _, half) in &results {
            let _ = writeln!(
                out,
                "{name:<20} |      {:5.1} {:5.1} {:5.1} {:5.1}      {:4.0} {:4.0} {:4.0} {:4.0}",
                half.avg(0),
                half.avg(1),
                half.avg(2),
                half.avg(3),
                half.win(0),
                half.win(1),
                half.win(2),
                half.win(3),
            );
        }
        print!("{out}");
    }
}
