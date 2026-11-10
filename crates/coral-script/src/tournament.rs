//! Mini tournaments: four bots play every seating, and one game is picked to show the final
//! ranking.

use coral_rules::{GameState, PLAYERS, PlayerId, Rules};

use crate::{BotScript, ScriptError, Turn, play_game, seats_for};

/// Every way of seating four entrants: `seating[seat] = entrant`.
pub fn seatings() -> Vec<[usize; PLAYERS]> {
    let mut all = Vec::new();
    for a in 0..PLAYERS {
        for b in 0..PLAYERS {
            for c in 0..PLAYERS {
                for d in 0..PLAYERS {
                    let seating = [a, b, c, d];
                    let mut used = [false; PLAYERS];
                    if seating
                        .iter()
                        .all(|&e| !std::mem::replace(&mut used[e], true))
                    {
                        all.push(seating);
                    }
                }
            }
        }
    }
    all
}

#[derive(Clone, Debug)]
pub struct TournamentGame {
    /// 1-based, in the order the games were played.
    pub number: usize,
    /// The entrant in each seat.
    pub seating: [usize; PLAYERS],
    /// Replays the game: each seat's bot is compiled with `seed + seat`.
    pub seed: u64,
    /// Final score of each entrant (by entrant, not by seat).
    pub scores: [u32; PLAYERS],
    pub state: GameState,
    pub turns: Vec<Turn>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub entrant: usize,
    pub average: f64,
    pub best: u32,
    pub worst: u32,
    /// Games won; a shared first place counts as a fraction.
    pub wins: f64,
    /// Average finishing place, 1 to 4 (shared places are averaged).
    pub average_place: f64,
}

/// How well the example game's final order matches the ranking by average.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Agreement {
    /// The game ended in exactly the same order.
    Exact,
    /// The same order, except two entrants next to each other in the ranking tied.
    AdjacentTie { above: usize, below: usize },
    /// No game matched; this one has the fewest pairs out of order (a tie counts as half).
    Closest { pairs_out_of_order: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Representative {
    /// Index into [`Tournament::games`].
    pub game: usize,
    pub agreement: Agreement,
}

#[derive(Clone, Debug)]
pub struct Tournament {
    /// How each entrant is shown: its `NAME`, told apart if two entrants share one.
    pub names: [String; PLAYERS],
    pub games: Vec<TournamentGame>,
    /// Best average first.
    pub standings: Vec<Standing>,
    pub representative: Representative,
}

/// Plays `rounds` games for every seating of the four `sources`, in parallel. Fails with the
/// entrant's index if a bot does not compile.
pub fn run_tournament(
    rules: &Rules,
    sources: &[String; PLAYERS],
    rounds: u32,
    seed: u64,
) -> Result<Tournament, (usize, ScriptError)> {
    let compile = |entrant: usize, seed: u64| {
        BotScript::compile(rules, &sources[entrant], seed).map_err(|e| (entrant, e))
    };
    let entrants: Vec<BotScript> = (0..PLAYERS)
        .map(|e| compile(e, seed))
        .collect::<Result<_, _>>()?;
    let entrants: [BotScript; PLAYERS] = entrants.try_into().expect("four entrants");
    let names = seats_for(&entrants).map(|seat| seat.name);

    let plan: Vec<(usize, [usize; PLAYERS], u64)> = (0..rounds as usize)
        .flat_map(|round| seatings().into_iter().map(move |s| (round, s)))
        .enumerate()
        .map(|(i, (_, seating))| (i, seating, seed + 1000 * (i as u64 + 1)))
        .collect();

    let play = |&(index, seating, game_seed): &(usize, [usize; PLAYERS], u64)| {
        play_seating(rules, sources, index, seating, game_seed)
    };
    // The browser build has no threads, so it plays the games one after another.
    #[cfg(target_arch = "wasm32")]
    let mut games: Vec<TournamentGame> = plan.iter().map(play).collect();
    #[cfg(not(target_arch = "wasm32"))]
    let mut games: Vec<TournamentGame> = {
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
        let chunk = plan.len().div_ceil(workers).max(1);
        std::thread::scope(|scope| {
            let handles: Vec<_> = plan
                .chunks(chunk)
                .map(|chunk| scope.spawn(move || chunk.iter().map(play).collect::<Vec<_>>()))
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().expect("game thread"))
                .collect()
        })
    };
    games.sort_by_key(|g| g.number);

    let standings = standings(&games);
    let averages: [f64; PLAYERS] = std::array::from_fn(|e| {
        standings
            .iter()
            .find(|s| s.entrant == e)
            .map_or(0.0, |s| s.average)
    });
    let scores: Vec<[u32; PLAYERS]> = games.iter().map(|g| g.scores).collect();
    let representative = pick_representative(&averages, &scores);
    Ok(Tournament {
        names,
        games,
        standings,
        representative,
    })
}

fn play_seating(
    rules: &Rules,
    sources: &[String; PLAYERS],
    index: usize,
    seating: [usize; PLAYERS],
    seed: u64,
) -> TournamentGame {
    let mut bots = PlayerId::ALL.map(|seat| {
        BotScript::compile(
            rules,
            &sources[seating[seat.index()]],
            seed + u64::from(seat.0),
        )
        .expect("compiled before")
    });
    let (state, turns) = play_game(rules, &mut bots);
    let by_seat = rules.scores(&state);
    let mut scores = [0; PLAYERS];
    for seat in 0..PLAYERS {
        scores[seating[seat]] = by_seat[seat];
    }
    TournamentGame {
        number: index + 1,
        seating,
        seed,
        scores,
        state,
        turns,
    }
}

fn standings(games: &[TournamentGame]) -> Vec<Standing> {
    let mut standings: Vec<Standing> = (0..PLAYERS)
        .map(|entrant| Standing {
            entrant,
            average: 0.0,
            best: 0,
            worst: u32::MAX,
            wins: 0.0,
            average_place: 0.0,
        })
        .collect();
    let n = games.len().max(1) as f64;
    for game in games {
        for (entrant, standing) in standings.iter_mut().enumerate() {
            let score = game.scores[entrant];
            let above = game.scores.iter().filter(|&&s| s > score).count() as f64;
            let level = game.scores.iter().filter(|&&s| s == score).count() as f64;
            standing.average += f64::from(score) / n;
            standing.best = standing.best.max(score);
            standing.worst = standing.worst.min(score);
            standing.average_place += (above + (level + 1.0) / 2.0) / n;
            if above == 0.0 {
                standing.wins += 1.0 / level;
            }
        }
    }
    standings.sort_by(|a, b| b.average.total_cmp(&a.average));
    standings
}

/// Picks the game whose final order best shows the ranking by `averages`: an exact match if one
/// exists, else one with a single tie between neighbours in the ranking, else the closest. Among
/// equally good games, the one whose scores are nearest the averages wins.
pub fn pick_representative(averages: &[f64; PLAYERS], games: &[[u32; PLAYERS]]) -> Representative {
    let mut ranking: Vec<usize> = (0..PLAYERS).collect();
    ranking.sort_by(|&a, &b| averages[b].total_cmp(&averages[a]));

    let distance = |scores: &[u32; PLAYERS]| -> f64 {
        (0..PLAYERS)
            .map(|e| (f64::from(scores[e]) - averages[e]).powi(2))
            .sum()
    };
    let classify = |scores: &[u32; PLAYERS]| -> (u8, Agreement) {
        let mut out_of_order = 0.0;
        let mut ties = Vec::new();
        for i in 0..PLAYERS {
            for j in i + 1..PLAYERS {
                let (high, low) = (ranking[i], ranking[j]);
                if averages[high] == averages[low] {
                    continue;
                }
                match scores[high].cmp(&scores[low]) {
                    std::cmp::Ordering::Greater => {}
                    std::cmp::Ordering::Equal => {
                        out_of_order += 0.5;
                        ties.push((i, j));
                    }
                    std::cmp::Ordering::Less => out_of_order += 1.0,
                }
            }
        }
        if out_of_order == 0.0 {
            (0, Agreement::Exact)
        } else if out_of_order == 0.5 && ties[0].1 == ties[0].0 + 1 {
            let (i, j) = ties[0];
            (
                1,
                Agreement::AdjacentTie {
                    above: ranking[i],
                    below: ranking[j],
                },
            )
        } else {
            (
                2,
                Agreement::Closest {
                    pairs_out_of_order: out_of_order,
                },
            )
        }
    };

    let mut best: Option<(u8, f64, f64, usize, Agreement)> = None;
    for (index, scores) in games.iter().enumerate() {
        let (level, agreement) = classify(scores);
        let order = match agreement {
            Agreement::Closest { pairs_out_of_order } => pairs_out_of_order,
            _ => 0.0,
        };
        let key = (level, order, distance(scores));
        let better = best.is_none_or(|(l, o, d, _, _)| key < (l, o, d));
        if better {
            best = Some((key.0, key.1, key.2, index, agreement));
        }
    }
    let (_, _, _, game, agreement) = best.expect("at least one game");
    Representative { game, agreement }
}
