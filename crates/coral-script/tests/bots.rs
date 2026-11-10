use coral_rules::{PLAYERS, Rules, RulesConfig};
use coral_script::{BotScript, play_game, run_tournament};

const LADDER: [(&str, &str); 5] = [
    ("Drifter", include_str!("../../../bots/level1_drifter.py")),
    ("Brute", include_str!("../../../bots/level2_brute.py")),
    ("Blocker", include_str!("../../../bots/level3_blocker.py")),
    ("Grower", include_str!("../../../bots/level4_grower.py")),
    (
        "Strategist",
        include_str!("../../../bots/level5_strategist.py"),
    ),
];

#[test]
fn every_bundled_bot_plays_a_whole_game_without_errors() {
    let rules = Rules::new(RulesConfig::default());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bots");
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "py") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let mut bots: [BotScript; PLAYERS] = std::array::from_fn(|seat| {
            BotScript::compile(&rules, &source, seat as u64)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        });
        let (state, turns) = play_game(&rules, &mut bots);
        assert!(state.is_over());
        for turn in &turns {
            assert_eq!(turn.decision.error, None, "{}", path.display());
        }
        checked += 1;
    }
    assert!(checked >= 6, "found {checked} bots");
}

/// Each level beats three copies of the level below over every seating, on the plain 12-wide reef
/// the ladder was tuned on.
#[test]
fn each_level_beats_the_level_below() {
    let rules = Rules::new(RulesConfig::plain());
    for pair in LADDER.windows(2) {
        let [(lower, lower_source), (higher, higher_source)] = pair else {
            unreachable!()
        };
        let sources =
            [higher_source, lower_source, lower_source, lower_source].map(|s| s.to_string());
        let tournament = run_tournament(&rules, &sources, 1, 1).unwrap();
        let average = |entrant: usize| {
            tournament
                .standings
                .iter()
                .find(|s| s.entrant == entrant)
                .unwrap()
                .average
        };
        let others = (1..PLAYERS).map(average).sum::<f64>() / 3.0;
        assert!(
            average(0) > others + 1.0,
            "{higher} {:.2} vs three {lower} {others:.2}",
            average(0)
        );
    }
}
