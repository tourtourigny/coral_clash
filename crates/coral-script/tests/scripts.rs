use std::time::Duration;

use coral_rules::{Move, PLAYERS, PlayerId, Rules, RulesConfig};
use coral_script::{
    BotScript, Decision, SEAT_COLORS, ScriptErrorKind, ScriptLimits, Seat, Turn, play_game,
    seats_for,
};

const STARTER: &str = coral_script::NEW_BOT;
const RANDOM: &str = include_str!("../../../bots/drifter.py");

fn rules() -> Rules {
    Rules::new(RulesConfig::plain())
}

fn bot(rules: &Rules, source: &str) -> BotScript {
    BotScript::compile(rules, source, 1).unwrap_or_else(|e| panic!("{e}"))
}

fn plain_seats() -> [Seat; PLAYERS] {
    PlayerId::ALL.map(|seat| Seat {
        name: format!("Bot {}", seat.index() + 1),
        color: SEAT_COLORS[seat.index()],
    })
}

/// Asks `source` for the first move of the game, as North.
fn first_decision(source: &str) -> Decision {
    let rules = rules();
    let mut script = bot(&rules, source);
    script.decide(&rules, &rules.initial_state(), PlayerId(0), &plain_seats())
}

#[test]
fn bots_choose_their_name_and_colour_or_get_the_seat_defaults() {
    let rules = rules();
    let named = bot(
        &rules,
        "NAME = 'Brain Coral'\nCOLOR = '#FF7F50'\ndef decide(state):\n    return PASS\n",
    );
    assert_eq!(named.info().name.as_deref(), Some("Brain Coral"));
    assert_eq!(named.info().color, Some([255, 127, 80]));

    let anonymous = bot(&rules, "def decide(state):\n    return PASS\n");
    let seat = Seat::for_bot(anonymous.info(), PlayerId(2));
    assert_eq!(seat.name, "Bot 3");
    assert_eq!(seat.color, SEAT_COLORS[2]);

    let long = bot(
        &rules,
        &format!(
            "NAME = '{}'\ndef decide(state):\n    return PASS\n",
            "x".repeat(40)
        ),
    );
    assert_eq!(
        long.info().name.as_ref().map(|n| n.chars().count()),
        Some(24)
    );

    let bad = BotScript::compile(
        &rules,
        "COLOR = 'coral'\ndef decide(state):\n    return PASS\n",
        1,
    )
    .expect_err("not a colour");
    assert!(bad.message.contains("COLOR"), "{bad}");
}

#[test]
fn identical_bots_in_two_seats_are_still_told_apart() {
    let rules = rules();
    let bots = [STARTER, STARTER, RANDOM, RANDOM].map(|source| bot(&rules, source));
    let seats = seats_for(&bots);
    let names: Vec<&str> = seats.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        ["Starter Reef", "Starter Reef (2)", "Drifter", "Drifter (2)"]
    );
    for (i, a) in seats.iter().enumerate() {
        for b in &seats[i + 1..] {
            assert_ne!(a.color, b.color);
        }
    }
}

#[test]
fn the_game_functions_match_the_engine() {
    let rules = rules();
    let state = rules.initial_state();
    let expected_moves = rules.legal_moves(&state).len();
    let east_moves = rules.legal_moves_for(&state, PlayerId(1)).len();
    let decision = first_decision(
        r#"
def decide(state):
    grid = board(state)
    print(len(grid), len(grid[0]), grid[0][0], grid[5][5])
    moves = legal_moves(state)
    print(len(moves), len(legal_moves(state, 1)), moves[0].piece, moves[0].size)
    print(scores(state), state.me, state.turn, state.turn_number, state.over)
    print(len(growth_cells(state)), sorted(PIECES)[0], PIECES["star"].size)
    print(state.players[2].name, len(state.players[0].remaining))
    print(len(legal_moves(state, player=1)), len(legal_moves(state, seat=1)), state.players[2].player, state.players[2].seat)
    return PASS
"#,
    );
    assert_eq!(decision.error, None);
    assert_eq!(
        decision.output,
        format!(
            "12 12 -1 None\n{expected_moves} {east_moves} polyp 1\n[0, 0, 0, 0] 0 0 0 False\n\
             1 boulder 5\nBot 3 11\n{east_moves} {east_moves} 2 2\n"
        )
    );
}

#[test]
fn apply_looks_ahead_without_changing_the_real_game() {
    let decision = first_decision(
        r#"
def decide(state):
    move = legal_moves(state)[-1]
    after = apply(state, move)
    print(after.turn, scores(after)[0] == move.size, scores(state)[0])
    deeper = apply(after, PASS)
    print(deeper.turn, deeper.turn_number, after.turn_number)
    return move
"#,
    );
    assert_eq!(decision.error, None);
    let lines: Vec<&str> = decision.output.lines().collect();
    assert_eq!(lines, ["1 True 0", "2 2 1"]);
    assert!(matches!(decision.mv, Move::Place(_)));
}

#[test]
fn a_returned_move_is_played_and_pass_passes() {
    let rules = rules();
    let state = rules.initial_state();
    let expected = rules.legal_moves(&state)[3];
    let decision = first_decision("def decide(state):\n    return legal_moves(state)[3]\n");
    assert_eq!(decision.mv, Move::Place(expected));
    assert_eq!(
        first_decision("def decide(state):\n    return PASS\n").mv,
        Move::Pass
    );
    assert_eq!(
        first_decision("def decide(state):\n    pass\n").mv,
        Move::Pass
    );
}

#[test]
fn bad_answers_and_errors_make_the_bot_pass_and_point_at_its_own_line() {
    let wrong = first_decision("def decide(state):\n    return 42\n");
    assert_eq!(wrong.mv, Move::Pass);
    assert!(wrong.error.is_some());

    let illegal =
        first_decision("def decide(state):\n    m = legal_moves(state, 1)[0]\n    return m\n");
    assert_eq!(illegal.mv, Move::Pass);
    assert_eq!(illegal.error.unwrap().kind, ScriptErrorKind::InvalidMove);

    let crash = first_decision(
        "def decide(state):\n    moves = legal_moves(state)\n    return moves[999]\n",
    );
    let error = crash.error.expect("index error");
    assert_eq!(error.kind, ScriptErrorKind::Runtime);
    assert_eq!(error.line, Some(3));

    let rules = rules();
    let syntax = BotScript::compile(&rules, "def decide(state):\n    return (\n", 1).unwrap_err();
    assert_eq!(syntax.kind, ScriptErrorKind::Syntax);
    let missing = BotScript::compile(&rules, "NAME = 'x'\n", 1).unwrap_err();
    assert_eq!(missing.kind, ScriptErrorKind::MissingDecide);
}

#[test]
fn memory_is_kept_between_a_bots_turns() {
    let rules = rules();
    let mut script = bot(
        &rules,
        "def decide(state):\n    state.memory['turns'] = state.memory.get('turns', 0) + 1\n    \
         print(state.memory['turns'])\n    return PASS\n",
    );
    let state = rules.initial_state();
    let outputs: Vec<String> = (0..3)
        .map(|_| {
            script
                .decide(&rules, &state, PlayerId(0), &plain_seats())
                .output
        })
        .collect();
    assert_eq!(outputs, ["1\n", "2\n", "3\n"]);
}

#[test]
fn runaway_bots_are_stopped() {
    let rules = rules();
    let limits = ScriptLimits {
        max_duration: Duration::from_millis(50),
        ..ScriptLimits::default()
    };
    let mut spinner = BotScript::compile_with_limits(
        &rules,
        "def decide(state):\n    while True:\n        pass\n",
        1,
        limits,
    )
    .unwrap();
    let decision = spinner.decide(&rules, &rules.initial_state(), PlayerId(0), &plain_seats());
    assert_eq!(decision.mv, Move::Pass);
    assert_eq!(decision.error.unwrap().kind, ScriptErrorKind::Runtime);
    let time = decision.time.expect("a stopped bot is timed too");
    assert!(time.bot >= Duration::from_millis(45), "{time:?}");
}

#[test]
fn bots_play_whole_games_without_errors_and_replay_identically() {
    let rules = rules();
    let play = || {
        let mut bots = [STARTER, RANDOM, STARTER, RANDOM].map(|source| bot(&rules, source));
        play_game(&rules, &mut bots)
    };
    let (state, turns) = play();
    let errors: Vec<_> = turns
        .iter()
        .filter_map(|t| t.decision.error.as_ref())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert!(state.is_over());
    let scores = rules.scores(&state);
    assert!(scores[0] > scores[1] && scores[2] > scores[3], "{scores:?}");
    let (state_again, turns_again) = play();
    let without_times = |turns: Vec<Turn>| {
        turns
            .into_iter()
            .map(|t| (t.seat, t.decision.mv, t.decision.output, t.decision.error))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (state_again, without_times(turns_again)),
        (state, without_times(turns)),
        "same bots and seeds give the same game"
    );
}

#[test]
fn turn_time_separates_the_bots_code_from_the_game_functions() {
    let looping = first_decision(
        "def decide(state):\n    x = 0\n    for i in range(300000):\n        x += i\n    return PASS\n",
    );
    let time = looping.time.expect("the bot was asked");
    assert!(time.bot > time.game * 10, "{time:?}");

    let playing_out = first_decision(
        "def decide(state):\n    for i in range(200):\n        playout(state)\n    return PASS\n",
    );
    let time = playing_out.time.expect("the bot was asked");
    assert!(time.game > time.bot, "{time:?}");
}

#[test]
fn playouts_finish_the_game_from_the_current_position() {
    let decision = first_decision(
        r#"
def decide(state):
    after = apply(state, legal_moves(state)[0])
    now = scores(after)
    for policy in ["random", "biggest"]:
        final = playout(after, policy)
        print(len(final), all([final[s] >= now[s] for s in range(4)]), sum(final) <= 112)
    return PASS
"#,
    );
    assert_eq!(decision.error, None);
    assert_eq!(decision.output, "4 True True\n4 True True\n");

    let bad = first_decision("def decide(state):\n    playout(state, 'clever')\n");
    assert!(bad.error.unwrap().message.contains("policy"));
}

#[test]
fn playouts_are_capped_per_turn() {
    let rules = rules();
    let limits = ScriptLimits {
        max_playouts: 5,
        ..ScriptLimits::default()
    };
    let mut script = BotScript::compile_with_limits(
        &rules,
        "def decide(state):\n    for i in range(6):\n        playout(state)\n",
        1,
        limits,
    )
    .unwrap();
    let decision = script.decide(&rules, &rules.initial_state(), PlayerId(0), &plain_seats());
    let error = decision.error.expect("the sixth playout is refused");
    assert!(error.message.contains("at most 5 playouts"), "{error}");
    assert_eq!(error.line, Some(3));
}

#[test]
fn a_monte_carlo_bot_replays_identically_from_its_seed() {
    let rules = rules();
    let source = include_str!("../../../bots/monte_carlo.py");
    let play = || {
        let mut bots = [source, STARTER, source, STARTER].map(|s| bot(&rules, s));
        play_game(&rules, &mut bots).0
    };
    assert_eq!(play(), play());
}

#[test]
fn bots_see_rocks_pearls_and_the_points_a_move_is_worth() {
    let rules = Rules::new(coral_rules::RulesConfig::garden());
    let mut script = bot(
        &rules,
        r#"
def decide(state):
    grid = board(state)
    print(len(ROCKS), len(PEARLS), PEARL_POINTS)
    print(grid[ROCKS[0][1]][ROCKS[0][0]], grid[PEARLS[0][1]][PEARLS[0][0]])
    moves = legal_moves(state)
    print(all([m.points == m.size + PEARL_POINTS * len([c for c in m.cells if c in PEARLS]) for m in moves]))
    return PASS
"#,
    );
    let decision = script.decide(&rules, &rules.initial_state(), PlayerId(0), &plain_seats());
    assert_eq!(decision.error, None);
    assert_eq!(decision.output, "13 8 3\n-2 -3\nTrue\n");
}

#[test]
fn bots_see_how_far_each_cell_is_and_whose_territory_it_is() {
    let rules = Rules::new(coral_rules::RulesConfig::default());
    let mut script = bot(
        &rules,
        r#"
def decide(state):
    near = distances(state)
    print(near[2][2], near[0][0], len(near), len(near[0]))
    owner = territory(state)
    print([sum([row.count(p) for row in owner]) for p in range(4)])
    print(owner[2][2], distances(state, player=2)[2][2] is None)
    return PASS
"#,
    );
    let decision = script.decide(&rules, &rules.initial_state(), PlayerId(0), &plain_seats());
    assert_eq!(decision.error, None);
    let lines: Vec<&str> = decision.output.lines().collect();
    assert_eq!(lines[0], "0 None 15 15");
    let counts: Vec<u32> = lines[1]
        .trim_matches(['[', ']'])
        .split(", ")
        .map(|n| n.parse().unwrap())
        .collect();
    assert!(
        counts[0] > 0 && counts.iter().all(|&c| c == counts[0]),
        "{counts:?}"
    );
    assert_eq!(lines[2], "0 True");
}

#[test]
fn every_legal_move_can_be_built_from_its_cells() {
    let rules = Rules::new(RulesConfig::default());
    let source = r#"
def decide(state):
    moves = legal_moves(state)
    for m in moves:
        assert make_move(state, m.cells) == m
        assert make_move(state, set(m.cells)) == m
    m = moves[(state.turn_number * 7) % len(moves)]
    return make_move(state, m.cells[::-1])
"#;
    let mut bots = [source; PLAYERS].map(|source| bot(&rules, source));
    let (_, turns) = play_game(&rules, &mut bots);
    let mut placed = 0;
    for turn in &turns {
        assert_eq!(turn.decision.error, None);
        placed += usize::from(turn.decision.mv != Move::Pass);
    }
    assert!(placed > 20, "{placed}");
}

#[test]
fn a_built_move_that_is_not_legal_says_why() {
    let decision = first_decision(
        r#"
def attempt(state, cells, player=None):
    try:
        make_move(state, cells, player)
        print("legal")
    except ValueError as e:
        print(e)

def decide(state):
    x, y = growth_cells(state)[0]
    attempt(state, [(x, y)])
    attempt(state, [(x, y)], 1)
    attempt(state, [(x + 1, y)])
    attempt(state, [(-1, y)])
    attempt(state, [(x + 1000, y)])
    attempt(state, [(x, y), (x + 1, y + 1)])
    attempt(state, [(x, y), (x, y)])
    attempt(state, [])
    attempt(state, [x, y])
    attempt(state, [(x, 1.5)])
    after = apply(apply(apply(apply(state, make_move(state, [(x, y)])), PASS), PASS), PASS)
    attempt(after, [(x, y)])
    attempt(after, [(x, y), (x + 1, y)])
    attempt(after, [(x + 1, y), (x + 2, y)])
    attempt(after, [(x + 1, y + 1), (x + 2, y + 1)])
    return PASS
"#,
    );
    assert_eq!(decision.error, None);
    let hint = "cells must be a list of (x, y) pairs, like [(2, 2), (3, 2)]";
    let shape = "these cells are not the shape of one of the pieces";
    let off = "the piece goes off the reef or onto a rock";
    assert_eq!(
        decision.output.lines().collect::<Vec<_>>(),
        [
            "legal",
            "the piece covers another player's start cell",
            "the first piece must cover your start cell",
            off,
            off,
            shape,
            shape,
            shape,
            hint,
            hint,
            "that piece is already on the board",
            "the piece overlaps another piece",
            "the piece shares an edge with your own coral",
            "legal",
        ]
    );
}

#[test]
fn returning_a_badly_built_move_passes_and_points_at_the_line() {
    let decision = first_decision(
        "def decide(state):\n    cells = [(6, 6)]\n    return make_move(state, cells)\n",
    );
    assert_eq!(decision.mv, Move::Pass);
    let error = decision.error.expect("not on the start cell");
    assert_eq!(error.line, Some(3));
    assert!(
        error.message.contains("must cover your start cell"),
        "{error}"
    );

    let too_late = first_decision(
        "def decide(state):\n    x, y = growth_cells(state, 1)[0]\n    \
         return make_move(state, [(x, y)], 1)\n",
    );
    assert_eq!(too_late.mv, Move::Pass);
    assert_eq!(too_late.error.unwrap().kind, ScriptErrorKind::InvalidMove);
}
