//! Compares 15-wide reef layouts with the current 14-wide XL garden. Every layout plays the
//! standard line-up (Drifter, Brute, Pearl Diver, Brute: one random bot and three greedy ones) in
//! every seating, and reports each bot's average score and how often anyone placed every piece.
//!
//! ```text
//! cargo run --release -p coral-script --example wide -- [ROUNDS]
//! ```

use coral_rules::{PLAYERS, PlayerId, Rules, RulesConfig, StartLayout, mirrored};
use coral_script::run_tournament;

const BOTS: [(&str, &str); PLAYERS] = [
    ("Drifter", include_str!("../../../bots/level1_drifter.py")),
    ("Brute", include_str!("../../../bots/level2_brute.py")),
    (
        "Pearl Diver",
        include_str!("../../../bots/basic_pearl_diver.py"),
    ),
    ("Brute", include_str!("../../../bots/level2_brute.py")),
];

fn wide(rocks: &[(i8, i8)], pearls: &[(i8, i8)]) -> RulesConfig {
    RulesConfig {
        rocks: mirrored(15, rocks),
        pearls: mirrored(15, pearls),
        ..RulesConfig::sized(15, StartLayout::Diagonal)
    }
}

/// The layouts compared, each mirrored across both axes so every corner faces the same reef.
fn layouts() -> Vec<(&'static str, RulesConfig)> {
    // Pearls in a ring around the middle, used by the open and garden layouts.
    let ring = [(7, 4), (4, 7), (6, 5), (5, 6)];
    vec![
        ("14 XL garden (current)", RulesConfig::garden_xl()),
        ("15 plain", RulesConfig::sized(15, StartLayout::Diagonal)),
        ("15 open (pearls only)", wide(&[], &ring)),
        (
            // The XL garden's ideas on 15: a centre cross, walls between corners, a rock on each
            // diagonal, and a ring of pearls.
            "15 garden",
            wide(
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
                &ring,
            ),
        ),
        (
            // A 3x3 rock block in the middle, small islands between the corners, pearls in the
            // channels between them.
            "15 islands",
            wide(
                &[(6, 6), (7, 6), (6, 7), (7, 7), (3, 5), (5, 3)],
                &[(5, 5), (7, 3), (3, 7), (6, 4), (4, 6)],
            ),
        ),
        (
            // A ring of rock arcs around the middle with gaps on the axes, the richest pearls
            // inside it, and short walls on the rim between corners.
            "15 rings",
            wide(
                &[(5, 4), (4, 5), (6, 3), (3, 6), (7, 1), (1, 7)],
                &[(7, 7), (6, 6), (7, 5), (5, 7)],
            ),
        ),
    ]
}

fn main() {
    let rounds: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let sources: [String; PLAYERS] = BOTS.map(|(_, source)| source.to_string());
    let mut rows = Vec::new();

    for (label, config) in layouts() {
        let rules = Rules::new(config);
        let empty = rules.initial_state();
        println!("{label}\n{}", rules.render(&empty));

        let tournament =
            run_tournament(&rules, &sources, rounds, 7).expect("the basic bots compile");
        let games = tournament.games.len() as f64;
        let mut totals = [0.0; PLAYERS];
        let mut perfect_games = 0usize;
        let mut perfect_players = 0usize;
        for game in &tournament.games {
            for (entrant, &score) in game.scores.iter().enumerate() {
                totals[entrant] += f64::from(score);
            }
            let perfect = PlayerId::ALL
                .into_iter()
                .filter(|&p| rules.remaining_pieces(&game.state, p).is_empty())
                .count();
            perfect_players += perfect;
            perfect_games += usize::from(perfect > 0);
        }
        let average = totals.map(|t| t / games);
        let brute = (average[1] + average[3]) / 2.0;
        rows.push((
            label,
            rules.board.cells().count(),
            rules.board.rocks.len(),
            rules.board.pearls.len(),
            [average[0], brute, average[2]],
            100.0 * perfect_games as f64 / games,
            perfect_players,
            games,
        ));
    }

    println!(
        "Line-up: Drifter (random), Brute, Pearl Diver, Brute; every seating, {rounds} rounds.\n\
         \"Perfect\": a player placed all 11 pieces (39 cells, plus any pearls they covered).\n"
    );
    println!(
        "{:<24} {:>6} {:>6} {:>7} {:>9} {:>7} {:>12} {:>10} {:>9}",
        "layout",
        "cells",
        "rocks",
        "pearls",
        "Drifter",
        "Brute",
        "Pearl Diver",
        "perfect",
        "players"
    );
    for (label, cells, rocks, pearls, avg, perfect, players, games) in rows {
        println!(
            "{label:<24} {cells:>6} {rocks:>6} {pearls:>7} {:>9.1} {:>7.1} {:>12.1} {:>9.1}% {:>9}",
            avg[0], avg[1], avg[2], perfect, players
        );
        let _ = games;
    }
    println!(
        "\n\"perfect\": games where at least one player placed every piece; \"players\": how many \
         player-games that was in total."
    );
}
