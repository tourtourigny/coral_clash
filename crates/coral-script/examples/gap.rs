//! Measures how clearly skill shows: the level 3 bot (Blocker) against weaker, equal-but-careless
//! and stronger bots, in two-player games (one colour each, opposite corners) on several board
//! sizes and in the four-player game.
//!
//! ```text
//! cargo run --release -p coral-script --example gap -- [OPENINGS]
//! ```
//!
//! Every game starts from a random first piece for each player, so bots that never use randomness
//! still play many different games. Two-player openings are played twice, swapping who starts;
//! in four-player games the Blocker rotates through every seat against three copies of the
//! opponent.

use coral_rules::{GameState, Move, PLAYERS, PlayerId, Rules, RulesConfig};
use coral_script::{BotScript, Seat, seats_for};

const DRIFTER: &str = include_str!("../../../bots/level1_drifter.py");
const BRUTE: &str = include_str!("../../../bots/level2_brute.py");
const BLOCKER: &str = include_str!("../../../bots/level3_blocker.py");
const STRATEGIST: &str = include_str!("../../../bots/level5_strategist.py");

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
}

#[derive(Clone, Copy)]
struct Player {
    source: &'static str,
    skips_half: bool,
}

const LEVEL3: Player = Player {
    source: BLOCKER,
    skips_half: false,
};

/// Plays one game. `seats[i]` is the player in seat `i`, or `None` when the seat is not playing.
fn play(rules: &Rules, seats: [Option<Player>; PLAYERS], opening: u64) -> [u32; PLAYERS] {
    let mut bots: Vec<Option<BotScript>> = seats
        .iter()
        .enumerate()
        .map(|(seat, player)| {
            player.map(|p| BotScript::compile(rules, p.source, opening * 7 + seat as u64).unwrap())
        })
        .collect();
    let shown: [Seat; PLAYERS] = {
        let filler = BotScript::compile(rules, BRUTE, 0).unwrap();
        let all: [BotScript; PLAYERS] =
            std::array::from_fn(|i| bots[i].clone().unwrap_or_else(|| filler.clone()));
        seats_for(&all)
    };
    let mut openings: Vec<Rng> = (0..PLAYERS)
        .map(|s| Rng(opening * 1_000 + s as u64))
        .collect();
    let mut skips = Rng(opening * 77 + 5);

    let mut state: GameState = rules.initial_state();
    while !state.is_over() {
        let seat = state.current;
        let moves = rules.legal_moves(&state);
        let player = seats[seat.index()].expect("only playing seats get turns");
        let mv = if moves.is_empty() {
            Move::Pass
        } else if !state.has_started(seat, rules.pieces.len()) {
            // A random first piece of size 4 or more, so games differ from the first move.
            let big: Vec<_> = moves
                .iter()
                .filter(|m| rules.pieces[usize::from(m.piece)].size >= 4)
                .copied()
                .collect();
            let pool = if big.is_empty() { &moves } else { &big };
            Move::Place(pool[openings[seat.index()].below(pool.len())])
        } else if player.skips_half && skips.below(2) == 0 {
            Move::Pass
        } else {
            let bot = bots[seat.index()].as_mut().expect("playing seat");
            bot.decide(rules, &state, seat, &shown).mv
        };
        state = rules.apply(&state, mv).expect("legal move");
    }
    rules.scores(&state)
}

#[derive(Default)]
struct Stats {
    games: f64,
    level3: Vec<f64>,
    others: Vec<f64>,
    level3_wins: f64,
    level3_max: f64,
    others_max: f64,
    other_seats: f64,
}

impl Stats {
    fn add(&mut self, scores: [u32; PLAYERS], level3: PlayerId, others: &[PlayerId], max: u32) {
        let mine = scores[level3.index()];
        let theirs: Vec<u32> = others.iter().map(|p| scores[p.index()]).collect();
        let best = theirs.iter().copied().max().unwrap_or(0);
        self.games += 1.0;
        self.level3.push(f64::from(mine));
        self.others
            .push(theirs.iter().map(|&s| f64::from(s)).sum::<f64>() / theirs.len() as f64);
        if mine > best {
            self.level3_wins += 1.0;
        } else if mine == best {
            let tied = 1 + theirs.iter().filter(|&&s| s == best).count();
            self.level3_wins += 1.0 / tied as f64;
        }
        self.level3_max += f64::from(u8::from(mine == max));
        self.others_max += theirs.iter().filter(|&&s| s == max).count() as f64;
        self.other_seats += theirs.len() as f64;
    }
}

fn mean_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    (mean, var.sqrt())
}

struct Setup {
    label: String,
    config: RulesConfig,
    two_player: bool,
}

fn run(setup: &Setup, opponent: Player, openings: u64) -> Stats {
    let rules = Rules::new(setup.config.clone());
    let max: u32 = rules.pieces.iter().map(|p| p.size as u32).sum();
    let mut stats = Stats::default();
    if setup.two_player {
        for opening in 0..openings {
            for (level3_seat, other_seat) in [(0usize, 2usize), (2, 0)] {
                let mut seats = [None; PLAYERS];
                seats[level3_seat] = Some(LEVEL3);
                seats[other_seat] = Some(opponent);
                let scores = play(&rules, seats, opening);
                stats.add(
                    scores,
                    PlayerId(level3_seat as u8),
                    &[PlayerId(other_seat as u8)],
                    max,
                );
            }
        }
    } else {
        // As many games as the two-player setups, with the Blocker cycling through every seat.
        for opening in 0..openings * 2 {
            let level3_seat = (opening % PLAYERS as u64) as usize;
            let mut seats = [Some(opponent); PLAYERS];
            seats[level3_seat] = Some(LEVEL3);
            let others: Vec<PlayerId> = PlayerId::ALL
                .into_iter()
                .filter(|p| p.index() != level3_seat)
                .collect();
            let scores = play(&rules, seats, opening);
            stats.add(scores, PlayerId(level3_seat as u8), &others, max);
        }
    }
    stats
}

fn main() {
    let openings: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(150);

    let opponents: [(&str, Player); 4] = [
        (
            "lvl3 vs lvl1",
            Player {
                source: DRIFTER,
                skips_half: false,
            },
        ),
        (
            "lvl3 vs lvl2",
            Player {
                source: BRUTE,
                skips_half: false,
            },
        ),
        (
            "lvl3 vs lvl3 half",
            Player {
                source: BLOCKER,
                skips_half: true,
            },
        ),
        (
            "lvl3 vs lvl5",
            Player {
                source: STRATEGIST,
                skips_half: false,
            },
        ),
    ];
    let mut setups = vec![Setup {
        label: "4 players, 12 wide".into(),
        config: RulesConfig::default(),
        two_player: false,
    }];
    for width in [12u8, 11, 10] {
        setups.push(Setup {
            label: format!("2 players, {width} wide"),
            config: RulesConfig::two_player(width),
            two_player: true,
        });
    }

    let results: Vec<(String, &str, Stats, usize)> = std::thread::scope(|scope| {
        let handles: Vec<_> = setups
            .iter()
            .flat_map(|setup| opponents.iter().map(move |o| (setup, o)))
            .map(|(setup, &(name, opponent))| {
                scope.spawn(move || {
                    let cells = Rules::new(setup.config.clone()).board.cells().count();
                    (
                        setup.label.clone(),
                        name,
                        run(setup, opponent, openings),
                        cells,
                    )
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    let mut last = String::new();
    for (label, name, stats, cells) in &results {
        if *label != last {
            println!("\n=== {label} ({cells} cells, max score 39) ===");
            println!(
                "{:<18} {:>6} {:>13} {:>13} {:>14} {:>8} {:>13}",
                "matchup",
                "games",
                "lvl3 (sd)",
                "opponent (sd)",
                "gap (sd)",
                "lvl3 win",
                "max lvl3/opp"
            );
            last.clone_from(label);
        }
        let (m3, s3) = mean_sd(&stats.level3);
        let (mo, so) = mean_sd(&stats.others);
        let gaps: Vec<f64> = stats
            .level3
            .iter()
            .zip(&stats.others)
            .map(|(a, b)| a - b)
            .collect();
        let (mg, sg) = mean_sd(&gaps);
        println!(
            "{:<18} {:>6} {:>6.1} ({:>4.1}) {:>6.1} ({:>4.1}) {:>+7.1} ({:>4.1}) {:>7.0}% {:>5.1}%/{:>4.1}%",
            name,
            stats.games,
            m3,
            s3,
            mo,
            so,
            mg,
            sg,
            100.0 * stats.level3_wins / stats.games,
            100.0 * stats.level3_max / stats.games,
            100.0 * stats.others_max / stats.other_seats,
        );
    }
}
