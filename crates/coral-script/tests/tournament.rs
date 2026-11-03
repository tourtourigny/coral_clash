use coral_rules::{PLAYERS, PlayerId, Rules, RulesConfig};
use coral_script::{
    Agreement, BotScript, pick_representative, play_game, run_tournament, seatings,
};

const STARTER: &str = include_str!("../../../bots/starter.py");
const RANDOM: &str = include_str!("../../../bots/level1_drifter.py");

/// Averages ranking entrants 0 > 1 > 2 > 3.
const AVERAGES: [f64; PLAYERS] = [30.0, 25.0, 20.0, 15.0];

#[test]
fn an_exact_match_is_preferred_and_the_most_typical_one_is_shown() {
    let games = [
        [30, 29, 20, 21], // 2 and 3 swapped
        [40, 25, 20, 2],  // exact but far from the averages
        [31, 24, 21, 14], // exact and close
        [30, 25, 25, 15], // adjacent tie
    ];
    let pick = pick_representative(&AVERAGES, &games);
    assert_eq!(pick.game, 2);
    assert_eq!(pick.agreement, Agreement::Exact);
}

#[test]
fn without_an_exact_match_a_tie_between_neighbours_in_the_ranking_is_accepted() {
    let games = [
        [30, 29, 20, 21], // 2 and 3 swapped
        [30, 20, 25, 20], // 1 and 3 tied (not neighbours), 1 and 2 swapped
        [30, 22, 22, 15], // 1 and 2 tied: neighbours
    ];
    let pick = pick_representative(&AVERAGES, &games);
    assert_eq!(pick.game, 2);
    assert_eq!(
        pick.agreement,
        Agreement::AdjacentTie { above: 1, below: 2 }
    );
}

#[test]
fn a_tie_between_non_neighbours_is_not_a_match_and_the_closest_game_is_shown() {
    let games = [
        [30, 20, 25, 20], // out of order and tied
        [30, 25, 20, 20], // only 2 and 3 tied: but they are neighbours
        [25, 30, 15, 20], // two swaps
    ];
    let pick = pick_representative(&AVERAGES, &games);
    assert_eq!(pick.game, 1, "neighbours tying is still the best available");

    let games = [[30, 24, 25, 20], [25, 30, 15, 20]];
    let pick = pick_representative(&AVERAGES, &games);
    assert_eq!(pick.game, 0);
    assert_eq!(
        pick.agreement,
        Agreement::Closest {
            pairs_out_of_order: 1.0
        }
    );
}

#[test]
fn entrants_with_equal_averages_may_finish_in_either_order() {
    let averages = [30.0, 20.0, 20.0, 10.0];
    let pick = pick_representative(&averages, &[[30, 18, 22, 10]]);
    assert_eq!(pick.agreement, Agreement::Exact);
}

#[test]
fn a_mini_tournament_plays_every_seating_and_its_example_game_replays() {
    let rules = Rules::new(RulesConfig::default());
    let sources = [STARTER, RANDOM, STARTER, RANDOM].map(str::to_string);
    let tournament = run_tournament(&rules, &sources, 1, 5).unwrap();

    assert_eq!(seatings().len(), 24);
    assert_eq!(tournament.games.len(), 24);
    for entrant in 0..PLAYERS {
        for seat in 0..PLAYERS {
            let games = tournament
                .games
                .iter()
                .filter(|g| g.seating[seat] == entrant)
                .count();
            assert_eq!(games, 6, "entrant {entrant} in seat {seat}");
        }
    }
    for standing in &tournament.standings {
        let total: u32 = tournament
            .games
            .iter()
            .map(|g| g.scores[standing.entrant])
            .sum();
        assert!((standing.average - f64::from(total) / 24.0).abs() < 1e-9);
    }
    let averages: Vec<f64> = tournament.standings.iter().map(|s| s.average).collect();
    assert!(
        averages.windows(2).all(|w| w[0] >= w[1]),
        "best average first"
    );
    let errors: usize = tournament
        .games
        .iter()
        .flat_map(|g| &g.turns)
        .filter(|t| t.decision.error.is_some())
        .count();
    assert_eq!(errors, 0);

    let example = &tournament.games[tournament.representative.game];
    let mut bots = PlayerId::ALL.map(|seat| {
        BotScript::compile(
            &rules,
            &sources[example.seating[seat.index()]],
            example.seed + u64::from(seat.0),
        )
        .unwrap()
    });
    let (state, _) = play_game(&rules, &mut bots);
    assert_eq!(
        state, example.state,
        "the example game replays from its seed"
    );
}
