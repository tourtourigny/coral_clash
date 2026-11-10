//! Plays one game between four bot files and prints the reef, each bot's output and the scores.
//!
//! ```text
//! cargo run --release -p coral-script --example game -- [--seed N] A.py B.py C.py D.py
//! ```
//!
//! Seats without a file run `bots/starter.py`.

use std::process::ExitCode;

use coral_rules::{Move, PlayerId, Rules, RulesConfig};
use coral_script::{BotScript, play_game, seats_for};

const STARTER: &str = include_str!("../../../bots/starter.py");

fn main() -> ExitCode {
    let mut seed = 1;
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--seed" {
            seed = args.next().and_then(|s| s.parse().ok()).unwrap_or(seed);
        } else {
            files.push(arg);
        }
    }

    let rules = Rules::new(RulesConfig::default());
    let mut bots = Vec::new();
    for seat in PlayerId::ALL {
        let source = match files.get(seat.index()) {
            Some(path) => match std::fs::read_to_string(path) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("seat {}: cannot read {path}: {error}", seat.index());
                    return ExitCode::FAILURE;
                }
            },
            None => STARTER.to_string(),
        };
        match BotScript::compile(&rules, &source, seed + u64::from(seat.0)) {
            Ok(bot) => bots.push(bot),
            Err(error) => {
                eprintln!("seat {}: {error}", seat.index());
                return ExitCode::FAILURE;
            }
        }
    }
    let mut bots: [BotScript; 4] = bots.try_into().expect("four bots");
    let seats = seats_for(&bots);

    let (state, turns) = play_game(&rules, &mut bots);
    for (number, turn) in turns.iter().enumerate() {
        let seat = &seats[turn.seat.index()];
        for line in turn.decision.output.lines() {
            println!("[{}] {line}", seat.name);
        }
        if let Some(error) = &turn.decision.error {
            println!("[{}] error: {error}", seat.name);
        }
        if let Move::Place(placement) = turn.decision.mv {
            let piece = &rules.pieces[usize::from(placement.piece)].name;
            println!("turn {:>2}: {} places {piece}", number + 1, seat.name);
        }
    }
    print!("\n{}", rules.render(&state));
    let scores = rules.scores(&state);
    for seat in PlayerId::ALL {
        let shown = &seats[seat.index()];
        println!(
            "{} {:<24} {} {:>2} points, pieces left: {}",
            ["N", "E", "S", "W"][seat.index()],
            shown.name,
            shown.hex_color(),
            scores[seat.index()],
            rules.remaining_pieces(&state, seat).len()
        );
    }
    ExitCode::SUCCESS
}
