//! A mini tournament between four bots: every seating is played, the bots are ranked by their
//! average score, and one game that ended in that same order is shown.
//!
//! ```text
//! cargo run --release -p coral-script --example tournament -- [--rounds N] [--seed S] [--width W | --garden | --garden-xl] A.py B.py C.py D.py
//! ```
//!
//! The standard 15-wide garden reef is used unless `--width` (a plain reef), `--garden` (the
//! 13-wide garden) or `--garden-xl` (the 14-wide one) is given.
//!
//! Missing bots are filled with `bots/starter.py`.

use std::process::ExitCode;

use coral_rules::{PLAYERS, PlayerId, Rules, RulesConfig, StartLayout};
use coral_script::{Agreement, run_tournament};

const STARTER: &str = include_str!("../../../bots/starter.py");
const SEAT_LETTERS: [&str; PLAYERS] = ["N", "E", "S", "W"];

fn main() -> ExitCode {
    let mut rounds = 1;
    let mut seed = 1;
    let mut width: Option<u8> = None;
    let mut garden = false;
    let mut garden_xl = false;
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--rounds" => rounds = args.next().and_then(|s| s.parse().ok()).unwrap_or(rounds),
            "--seed" => seed = args.next().and_then(|s| s.parse().ok()).unwrap_or(seed),
            "--width" => width = args.next().and_then(|s| s.parse().ok()),
            "--garden" => garden = true,
            "--garden-xl" => garden_xl = true,
            _ => files.push(arg),
        }
    }
    let paths: [String; PLAYERS] = std::array::from_fn(|i| {
        files
            .get(i)
            .cloned()
            .unwrap_or_else(|| "bots/starter.py".into())
    });
    let mut sources = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        let source = if files.get(i).is_some() {
            match std::fs::read_to_string(path) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("cannot read {path}: {error}");
                    return ExitCode::FAILURE;
                }
            }
        } else {
            STARTER.to_string()
        };
        sources.push(source);
    }
    let sources: [String; PLAYERS] = sources.try_into().expect("four bots");

    let config = if garden {
        RulesConfig::garden()
    } else if garden_xl {
        RulesConfig::garden_xl()
    } else if let Some(width) = width {
        RulesConfig::sized(width, StartLayout::Diagonal)
    } else {
        RulesConfig::default()
    };
    let width = config.width;
    let rules = Rules::new(config);
    let tournament = match run_tournament(&rules, &sources, rounds, seed) {
        Ok(tournament) => tournament,
        Err((entrant, error)) => {
            eprintln!("{}: {error}", paths[entrant]);
            return ExitCode::FAILURE;
        }
    };
    let names = &tournament.names;

    println!(
        "Mini tournament: {} games (every seating, {rounds} round{}), {width}-wide reef\n",
        tournament.games.len(),
        if rounds == 1 { "" } else { "s" }
    );
    println!(
        "{:<5} {:<26} {:>7} {:>5} {:>6} {:>6} {:>10} {:>10}",
        "rank", "bot", "average", "best", "worst", "wins", "avg place", "all placed"
    );
    for (rank, standing) in tournament.standings.iter().enumerate() {
        let maxed = tournament
            .games
            .iter()
            .filter(|g| {
                let seat = g
                    .seating
                    .iter()
                    .position(|&e| e == standing.entrant)
                    .unwrap();
                rules
                    .remaining_pieces(&g.state, PlayerId(seat as u8))
                    .is_empty()
            })
            .count();
        println!(
            "{:<5} {:<26} {:>7.2} {:>5} {:>6} {:>6.1} {:>10.2} {:>9.1}%",
            rank + 1,
            names[standing.entrant],
            standing.average,
            standing.best,
            standing.worst,
            standing.wins,
            standing.average_place,
            100.0 * maxed as f64 / tournament.games.len() as f64
        );
    }

    let representative = &tournament.representative;
    let game = &tournament.games[representative.game];
    let verdict = match representative.agreement {
        Agreement::Exact => "ended in exactly the same order as the averages".to_string(),
        Agreement::AdjacentTie { above, below } => format!(
            "ended in the same order as the averages, except {} and {} tied",
            names[above], names[below]
        ),
        Agreement::Closest { pairs_out_of_order } => format!(
            "is the closest to the averages' order ({pairs_out_of_order} pairs out of order; \
             no game matched it)"
        ),
    };
    println!("\nExample game: game {} {verdict}.", game.number);
    let mut order: Vec<usize> = (0..PLAYERS).collect();
    order.sort_by(|&a, &b| game.scores[b].cmp(&game.scores[a]));
    for entrant in order {
        let seat = game.seating.iter().position(|&e| e == entrant).unwrap();
        println!(
            "  {:>2} points  {:<26} seat {}",
            game.scores[entrant], names[entrant], SEAT_LETTERS[seat]
        );
    }
    print!("\n{}", rules.render(&game.state));
    let seat_files: Vec<&str> = game.seating.iter().map(|&e| paths[e].as_str()).collect();
    println!(
        "\nReplay it: cargo run --release -p coral-script --example game -- --seed {} {}",
        game.seed,
        seat_files.join(" ")
    );
    ExitCode::SUCCESS
}
