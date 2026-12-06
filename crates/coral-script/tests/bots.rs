use coral_rules::{PLAYERS, Rules, RulesConfig};
use coral_script::{BotScript, play_game};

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
