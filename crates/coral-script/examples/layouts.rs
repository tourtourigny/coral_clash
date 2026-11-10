//! Compares reef layouts by how far apart they push the bots: every bot plays against three
//! Blockers (level 3) from random openings, and the spread of their score gaps shows how
//! distinguishable the bots are on that layout.
//!
//! ```text
//! cargo run --release -p coral-script --example layouts -- [GAMES]
//! ```

use coral_rules::{Move, PLAYERS, PlayerId, Rules, RulesConfig, StartLayout};
use coral_script::{BotScript, Seat, seats_for};

const BLOCKER: &str = include_str!("../../../bots/level3_blocker.py");
const BOTS: [(&str, &str); 7] = [
    ("Drifter", include_str!("../../../bots/level1_drifter.py")),
    ("Brute", include_str!("../../../bots/level2_brute.py")),
    ("Grower", include_str!("../../../bots/level4_grower.py")),
    (
        "Strategist",
        include_str!("../../../bots/level5_strategist.py"),
    ),
    (
        "Tidecaster",
        include_str!("../../../bots/alt_montecarlo.py"),
    ),
    ("Urchin", include_str!("../../../bots/alt_paranoid.py")),
    (
        "Cartographer",
        include_str!("../../../bots/alt_territory.py"),
    ),
];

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

/// One game: `bot` in seat `seat`, Blockers elsewhere, every player's first piece at random.
/// Returns the bot's score minus the Blockers' average, and whether anyone placed every piece.
fn play(rules: &Rules, bot: &str, seat: usize, opening: u64) -> (f64, bool) {
    let mut bots: Vec<BotScript> = (0..PLAYERS)
        .map(|s| {
            let source = if s == seat { bot } else { BLOCKER };
            BotScript::compile(rules, source, opening * 7 + s as u64).unwrap()
        })
        .collect();
    let shown: [Seat; PLAYERS] = seats_for(&bots.clone().try_into().expect("four bots"));
    let mut openings: Vec<Rng> = (0..PLAYERS)
        .map(|s| Rng(opening * 1_000 + s as u64))
        .collect();
    let mut state = rules.initial_state();
    while !state.is_over() {
        let current = state.current;
        let moves = rules.legal_moves(&state);
        let mv = if moves.is_empty() {
            Move::Pass
        } else if !state.has_started(current, rules.pieces.len()) {
            let big: Vec<_> = moves
                .iter()
                .filter(|m| rules.pieces[usize::from(m.piece)].size >= 4)
                .copied()
                .collect();
            let pool = if big.is_empty() { &moves } else { &big };
            Move::Place(pool[openings[current.index()].below(pool.len())])
        } else {
            bots[current.index()]
                .decide(rules, &state, current, &shown)
                .mv
        };
        state = rules.apply(&state, mv).expect("legal move");
    }
    let scores = rules.scores(&state);
    let others: u32 = PlayerId::ALL
        .into_iter()
        .filter(|p| p.index() != seat)
        .map(|p| scores[p.index()])
        .sum();
    let all_placed = PlayerId::ALL
        .into_iter()
        .any(|p| rules.remaining_pieces(&state, p).is_empty());
    (
        f64::from(scores[seat]) - f64::from(others) / 3.0,
        all_placed,
    )
}

fn mean_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    (mean, var.sqrt())
}

fn main() {
    let games: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);

    let garden = RulesConfig::garden();
    let layouts: Vec<(&str, RulesConfig)> = vec![
        ("12 wide plain", RulesConfig::default()),
        (
            "13 wide plain",
            RulesConfig::sized(13, StartLayout::Diagonal),
        ),
        (
            "13 wide rocks",
            RulesConfig {
                pearls: Vec::new(),
                ..garden.clone()
            },
        ),
        (
            "13 wide pearls",
            RulesConfig {
                rocks: Vec::new(),
                ..garden.clone()
            },
        ),
        ("13 wide rocks+pearls", garden),
        (
            "14 wide plain",
            RulesConfig::sized(14, StartLayout::Diagonal),
        ),
        (
            "14 wide rocks",
            RulesConfig {
                pearls: Vec::new(),
                ..RulesConfig::garden_xl()
            },
        ),
        (
            "14 wide pearls",
            RulesConfig {
                rocks: Vec::new(),
                ..RulesConfig::garden_xl()
            },
        ),
        ("14 wide rocks+pearls", RulesConfig::garden_xl()),
    ];

    let results: Vec<Vec<(f64, f64, f64)>> = std::thread::scope(|scope| {
        let handles: Vec<Vec<_>> = layouts
            .iter()
            .map(|(_, config)| {
                BOTS.iter()
                    .map(|&(_, source)| {
                        let config = config.clone();
                        scope.spawn(move || {
                            let rules = Rules::new(config);
                            let played: Vec<(f64, bool)> = (0..games)
                                .map(|g| play(&rules, source, (g % PLAYERS as u64) as usize, g))
                                .collect();
                            let gaps: Vec<f64> = played.iter().map(|p| p.0).collect();
                            let (mean, sd) = mean_sd(&gaps);
                            let maxed = played.iter().filter(|p| p.1).count() as f64;
                            (mean, sd, maxed / games as f64)
                        })
                    })
                    .collect()
            })
            .collect();
        handles
            .into_iter()
            .map(|row| row.into_iter().map(|h| h.join().unwrap()).collect())
            .collect()
    });

    println!(
        "Score gap of each bot against three Blockers ({games} games each, random openings).\n\
         Each cell: average gap, then its standard error (sd / sqrt(games)).\n"
    );
    print!("{:<22}", "layout");
    for (name, _) in BOTS {
        print!(" {:>13}", name);
    }
    println!(" {:>20} {:>11}", "spread of bots", "all placed");
    for ((label, _), row) in layouts.iter().zip(&results) {
        print!("{label:<22}");
        for &(mean, sd, _) in row {
            print!(" {:>+7.2} ±{:>4.2}", mean, sd / (games as f64).sqrt());
        }
        let means: Vec<f64> = row.iter().map(|r| r.0).collect();
        let skilled: Vec<f64> = means[2..].to_vec();
        let (_, spread_all) = mean_sd(&means);
        let (_, spread_skilled) = mean_sd(&skilled);
        let maxed = 100.0 * row.iter().map(|r| r.2).sum::<f64>() / row.len() as f64;
        println!("   all {spread_all:4.2} / top {spread_skilled:4.2} {maxed:>9.1}%");
    }
    println!(
        "\n\"spread of bots\": standard deviation of the bots' average gaps, over all seven and over\n\
         the five stronger ones (Grower to Cartographer). \"all placed\": games in which any player\n\
         placed every piece."
    );
}
