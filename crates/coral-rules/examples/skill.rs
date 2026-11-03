//! Mixed-skill line-ups played over every seat permutation, as in a tournament where each group
//! of four bots plays once from each possible seating. Reports, per bot type, the average score,
//! how often it reaches the maximum (all pieces placed) and its share of wins.
//!
//! ```text
//! cargo run --release -p coral-rules --example skill -- [ROUNDS]
//! ```
//!
//! Each line-up plays ROUNDS x 24 games (24 seatings), on a 12- and a 13-wide board with
//! diagonal starts.

#[path = "bots/mod.rs"]
mod bots;

use std::collections::BTreeMap;

use bots::{Bot, Rng, choose};
use coral_rules::{Move, PLAYERS, PlayerId, Rules, RulesConfig, StartLayout};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Player {
    Expert,
    Greedy,
    Random,
    /// Greedy, but skips half of its turns.
    HalfGreedy,
    /// Random, but skips half of its turns.
    HalfRandom,
}

impl Player {
    fn label(self) -> &'static str {
        match self {
            Player::Expert => "expert",
            Player::Greedy => "greedy",
            Player::Random => "random",
            Player::HalfGreedy => "half-greedy",
            Player::HalfRandom => "half-random",
        }
    }

    fn bot(self) -> Bot {
        match self {
            Player::Expert => Bot::Expert,
            Player::Greedy | Player::HalfGreedy => Bot::Greedy,
            Player::Random | Player::HalfRandom => Bot::Random,
        }
    }

    fn skips_half(self) -> bool {
        matches!(self, Player::HalfGreedy | Player::HalfRandom)
    }
}

#[derive(Default, Clone)]
struct Stats {
    games: u32,
    score: f64,
    score_sq: f64,
    perfect: u32,
    wins: f64,
}

fn permutations() -> Vec<[usize; PLAYERS]> {
    let mut all = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let p = [a, b, c, d];
                    let mut seen = [false; 4];
                    if p.iter().all(|&i| !std::mem::replace(&mut seen[i], true)) {
                        all.push(p);
                    }
                }
            }
        }
    }
    all
}

/// Plays `lineup` (four players) once per seating per round; returns stats per player type.
fn play_lineup(rules: &Rules, lineup: [Player; PLAYERS], rounds: u32) -> BTreeMap<Player, Stats> {
    let full: u32 = rules.pieces.iter().map(|p| p.size as u32).sum();
    let mut stats: BTreeMap<Player, Stats> = BTreeMap::new();
    let mut seed = 1u64;
    for _ in 0..rounds {
        for seating in permutations() {
            seed += 1;
            let mut rng = Rng(seed * 104_729);
            let seats: [Player; PLAYERS] = seating.map(|i| lineup[i]);
            let mut state = rules.initial_state();
            while !state.is_over() {
                let player = seats[state.current.index()];
                let mv = if player.skips_half() && rng.below(2) == 0 {
                    Move::Pass
                } else {
                    choose(rules, &state, player.bot(), &mut rng)
                };
                state = rules.apply(&state, mv).expect("legal");
            }
            let scores = rules.scores(&state);
            let best = *scores.iter().max().unwrap();
            let winners = scores.iter().filter(|&&s| s == best).count() as f64;
            for seat in PlayerId::ALL {
                let score = scores[seat.index()];
                let entry = stats.entry(seats[seat.index()]).or_default();
                entry.games += 1;
                entry.score += f64::from(score);
                entry.score_sq += f64::from(score) * f64::from(score);
                entry.perfect += u32::from(score == full);
                if score == best {
                    entry.wins += 1.0 / winners;
                }
            }
        }
    }
    stats
}

fn main() {
    let rounds: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);

    use Player::*;
    let lineups: Vec<(&str, [Player; PLAYERS])> = vec![
        ("4 greedy", [Greedy, Greedy, Greedy, Greedy]),
        ("4 expert", [Expert, Expert, Expert, Expert]),
        ("ladder", [Expert, Greedy, Random, HalfGreedy]),
        ("expert vs 3 greedy", [Expert, Greedy, Greedy, Greedy]),
        (
            "2 greedy + 2 half-greedy",
            [Greedy, Greedy, HalfGreedy, HalfGreedy],
        ),
        (
            "2 expert + 2 half-greedy",
            [Expert, Expert, HalfGreedy, HalfGreedy],
        ),
        (
            "2 expert + 2 half-random",
            [Expert, Expert, HalfRandom, HalfRandom],
        ),
    ];

    for width in [12u8, 13] {
        let rules = Rules::new(RulesConfig::sized(width, StartLayout::Diagonal));
        let cells = rules.board.cells().count();
        let results: Vec<_> = std::thread::scope(|scope| {
            let handles: Vec<_> = lineups
                .iter()
                .map(|&(name, lineup)| {
                    let rules = &rules;
                    scope.spawn(move || (name, play_lineup(rules, lineup, rounds)))
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });

        println!(
            "\n=== {width}-wide board ({cells} cells, max score 39), diagonal starts, {} games per line-up ===",
            rounds * 24
        );
        println!(
            "{:<26} {:<12} {:>6} {:>5} {:>8} {:>6}",
            "line-up", "bot", "score", "sd", "perfect", "win%"
        );
        for (name, stats) in results {
            for (player, s) in stats {
                let n = f64::from(s.games);
                let mean = s.score / n;
                let sd = (s.score_sq / n - mean * mean).max(0.0).sqrt();
                let share = n / (rounds * 24) as f64;
                println!(
                    "{name:<26} {:<12} {mean:6.1} {sd:5.1} {:7.1}% {:5.0}%",
                    player.label(),
                    100.0 * f64::from(s.perfect) / n,
                    100.0 * s.wins / n * share,
                );
            }
        }
    }
}
