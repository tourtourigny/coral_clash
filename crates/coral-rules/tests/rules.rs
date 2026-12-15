use std::collections::BTreeSet;

use coral_rules::{
    Cell, Ending, GameState, Move, MoveError, PLAYERS, Placement, PlayerId, Rules, RulesConfig,
    StartLayout, rotate_clockwise,
};

fn rules(layout: StartLayout) -> Rules {
    Rules::new(RulesConfig::with_start(layout))
}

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

/// Plays random legal moves, passing now and then, and calls `check` after every move.
fn random_game(rules: &Rules, seed: u64, mut check: impl FnMut(&GameState)) -> GameState {
    let mut rng = Rng(seed);
    let mut state = rules.initial_state();
    while !state.is_over() {
        let moves = rules.legal_moves(&state);
        let mv = if moves.is_empty() || rng.below(10) == 0 {
            Move::Pass
        } else {
            Move::Place(moves[rng.below(moves.len())])
        };
        state = rules.apply(&state, mv).expect("legal moves apply");
        check(&state);
    }
    state
}

/// The piece `name` laid so its first orientation's (0, 0) is at (x, y).
fn place(rules: &Rules, name: &str, x: i8, y: i8) -> Placement {
    Placement {
        piece: rules.pieces.iter().position(|p| p.name == name).unwrap() as u8,
        orientation: 0,
        x,
        y,
    }
}

#[test]
fn the_board_is_a_circle_twelve_cells_wide_that_looks_the_same_from_every_seat() {
    for layout in [
        StartLayout::Center,
        StartLayout::Edge,
        StartLayout::Diagonal,
    ] {
        let rules = rules(layout);
        let board = &rules.board;
        let cells: BTreeSet<Cell> = board.cells().collect();
        assert_eq!(cells.len(), 112);
        for y in [0i8, 11] {
            assert_eq!(cells.iter().filter(|c| c.y == y).count(), 4, "row {y}");
        }
        assert_eq!(cells.iter().filter(|c| c.y == 5).count(), 12);
        for &cell in &cells {
            assert!(
                board.contains(rotate_clockwise(cell, board.width)),
                "{cell:?}"
            );
        }
        for player in PlayerId::ALL {
            let start = board.start_cells[player.index()];
            assert!(board.contains(start), "{layout:?} {player:?}");
            assert_eq!(
                rotate_clockwise(start, board.width),
                board.start_cells[player.next().index()]
            );
        }
    }
}

#[test]
fn larger_boards_keep_every_start_layout_symmetric() {
    for width in [13, 14] {
        for layout in [
            StartLayout::Center,
            StartLayout::Edge,
            StartLayout::Diagonal,
        ] {
            let rules = Rules::new(RulesConfig::sized(width, layout));
            let board = &rules.board;
            for player in PlayerId::ALL {
                let start = board.start_cells[player.index()];
                assert!(board.contains(start), "{width} {layout:?} {player:?}");
                assert_eq!(
                    rotate_clockwise(start, width),
                    board.start_cells[player.next().index()]
                );
            }
            let state = rules.initial_state();
            assert!(!rules.legal_moves(&state).is_empty());
        }
    }
}

#[test]
fn diagonal_starts_sit_on_the_rim_between_two_sides() {
    let rules = rules(StartLayout::Diagonal);
    let start = rules.board.start_cells[0];
    assert_eq!(start.x, start.y, "on the main diagonal");
    assert!(
        !rules.board.contains(start.offset(-1, -1)),
        "outermost cell of the diagonal"
    );
}

#[test]
fn edge_starts_sit_on_the_rim_and_centre_starts_near_the_middle() {
    let edge = rules(StartLayout::Edge);
    let north = edge.board.start_cells[0];
    assert_eq!(north.y, 0, "on the top row");
    assert!(!edge.board.contains(north.offset(0, -1)));

    let centre = rules(StartLayout::Center);
    for start in centre.board.start_cells {
        let dx = f32::from(start.x) - 5.5;
        let dy = f32::from(start.y) - 5.5;
        assert!(
            (dx * dx + dy * dy).sqrt() < 3.0,
            "{start:?} is near the middle"
        );
    }
}

#[test]
fn each_piece_has_its_distinct_rotations_and_mirror_images() {
    let rules = rules(StartLayout::Center);
    let counts: Vec<(&str, usize)> = rules
        .pieces
        .iter()
        .map(|p| (p.name.as_str(), p.orientations.len()))
        .collect();
    assert_eq!(
        counts,
        [
            ("polyp", 1),
            ("bud", 2),
            ("rod", 2),
            ("elbow", 4),
            ("staghorn", 2),
            ("hook", 8),
            ("fan", 4),
            ("wave", 4),
            ("boulder", 1),
            ("plume", 8),
            ("star", 1),
        ]
    );
    assert_eq!(rules.pieces.iter().map(|p| p.size).sum::<usize>(), 39);
}

#[test]
fn the_first_piece_must_cover_the_players_own_start_cell() {
    let rules = rules(StartLayout::Edge);
    let state = rules.initial_state();
    let start = rules.board.start_cells[0];
    let polyp = |cell: Cell| place(&rules, "polyp", cell.x, cell.y);

    assert_eq!(
        rules.check(&state, PlayerId(0), polyp(start.offset(1, 1))),
        Err(MoveError::MustCoverStart)
    );
    assert_eq!(rules.check(&state, PlayerId(0), polyp(start)), Ok(()));
    assert_eq!(
        rules.check(&state, PlayerId(0), polyp(rules.board.start_cells[1])),
        Err(MoveError::StartCellReserved),
        "nobody may take another player's start cell"
    );
    assert_eq!(
        rules.check(&state, PlayerId(0), polyp(start.offset(0, -1))),
        Err(MoveError::OffBoard)
    );
}

#[test]
fn later_pieces_touch_own_coral_only_at_corners_but_may_touch_opponents_anywhere() {
    let rules = rules(StartLayout::Center);
    let north = rules.board.start_cells[0];
    let mut state = rules.initial_state();
    state = rules
        .apply(
            &state,
            Move::Place(place(&rules, "polyp", north.x, north.y)),
        )
        .unwrap();
    // Skip East, South and West so it is North's turn again.
    for _ in 0..3 {
        state = rules.apply(&state, Move::Pass).unwrap();
    }

    let bud = |dx: i8, dy: i8| place(&rules, "bud", north.x + dx, north.y + dy);
    assert_eq!(
        rules.check(&state, PlayerId(0), bud(1, 0)),
        Err(MoveError::TouchesOwnEdge)
    );
    assert_eq!(
        rules.check(&state, PlayerId(0), bud(-3, 2)),
        Err(MoveError::NoCornerContact)
    );
    assert_eq!(rules.check(&state, PlayerId(0), bud(1, 1)), Ok(()));
    let polyp_again = place(&rules, "polyp", north.x + 1, north.y + 1);
    assert_eq!(
        rules.check(&state, PlayerId(0), polyp_again),
        Err(MoveError::PieceAlreadyPlaced)
    );
    let over_own = place(&rules, "rod", north.x, north.y);
    assert_eq!(
        rules.check(&state, PlayerId(0), over_own),
        Err(MoveError::Occupied)
    );

    // East's first piece may sit right against North's coral.
    let mut east_turn = state.clone();
    east_turn.current = PlayerId(1);
    let east = rules.board.start_cells[1];
    assert_eq!(
        rules.check(
            &east_turn,
            PlayerId(1),
            place(&rules, "polyp", east.x, east.y)
        ),
        Ok(())
    );
}

/// Every placement that passes `check`, found by trying every piece everywhere.
fn brute_force_moves(rules: &Rules, state: &GameState, player: PlayerId) -> Vec<Placement> {
    let mut moves = Vec::new();
    let w = rules.board.width as i8;
    for (piece, p) in rules.pieces.iter().enumerate() {
        for orientation in 0..p.orientations.len() {
            for y in -5..w + 5 {
                for x in -5..w + 5 {
                    let placement = Placement {
                        piece: piece as u8,
                        orientation: orientation as u8,
                        x,
                        y,
                    };
                    if rules.check(state, player, placement).is_ok() {
                        moves.push(placement);
                    }
                }
            }
        }
    }
    moves.sort();
    moves
}

#[test]
fn legal_moves_lists_exactly_the_placements_the_rules_allow() {
    for layout in [
        StartLayout::Center,
        StartLayout::Edge,
        StartLayout::Diagonal,
    ] {
        let rules = rules(layout);
        for seed in 0..6 {
            random_game(&rules, seed, |state| {
                if state.is_over() {
                    return;
                }
                for player in PlayerId::ALL {
                    assert_eq!(
                        rules.legal_moves_for(state, player),
                        brute_force_moves(&rules, state, player),
                        "{layout:?} seed {seed} turn {} player {player:?}",
                        state.turn
                    );
                }
            });
        }
    }
}

#[test]
fn moves_outside_the_legal_list_are_refused_and_leave_the_state_unchanged() {
    let rules = rules(StartLayout::Center);
    let state = rules.initial_state();
    let legal = rules.legal_moves(&state);
    let illegal = Placement {
        piece: 0,
        orientation: 0,
        x: 0,
        y: 0,
    };
    assert!(!legal.contains(&illegal));
    assert!(rules.apply(&state, Move::Place(illegal)).is_err());
    assert_eq!(state, rules.initial_state());

    let after = rules.apply(&state, Move::Place(legal[0])).unwrap();
    assert_eq!(
        rules.apply(&after, Move::Place(legal[0])),
        Err(MoveError::Occupied),
        "the same cells are taken now"
    );
}

#[test]
fn three_full_rounds_without_a_placement_end_the_game() {
    let rules = rules(StartLayout::Edge);
    let mut state = rules.initial_state();
    for _ in 0..PLAYERS * 3 - 1 {
        state = rules.apply(&state, Move::Pass).unwrap();
        assert!(!state.is_over());
    }
    // A placement resets the count.
    let mv = rules.legal_moves(&state)[0];
    state = rules.apply(&state, Move::Place(mv)).unwrap();
    for _ in 0..PLAYERS * 3 - 1 {
        state = rules.apply(&state, Move::Pass).unwrap();
    }
    assert!(!state.is_over());
    state = rules.apply(&state, Move::Pass).unwrap();
    assert_eq!(state.ending, Some(Ending::Stalled));
    assert_eq!(rules.apply(&state, Move::Pass), Err(MoveError::GameOver));
}

#[test]
fn every_game_ends_and_the_score_is_the_cells_each_player_covers() {
    for layout in [
        StartLayout::Center,
        StartLayout::Edge,
        StartLayout::Diagonal,
    ] {
        let rules = rules(layout);
        for seed in 0..40 {
            let end = random_game(&rules, seed, |state| {
                for player in PlayerId::ALL {
                    let placed: usize = (0..rules.pieces.len())
                        .filter(|&i| !state.has_piece(player, i))
                        .map(|i| rules.pieces[i].size)
                        .sum();
                    assert_eq!(rules.scores(state)[player.index()] as usize, placed);
                }
            });
            match end.ending {
                Some(Ending::NoMovesLeft) => {
                    for player in PlayerId::ALL {
                        assert!(rules.legal_moves_for(&end, player).is_empty());
                    }
                }
                Some(Ending::Stalled) => {}
                None => panic!("the game must have ended"),
            }
            assert!(
                end.turn < 500,
                "{layout:?} seed {seed} ran {} turns",
                end.turn
            );
        }
    }
}

#[test]
fn a_game_replays_identically_from_its_moves() {
    let rules = rules(StartLayout::Center);
    let played = random_game(&rules, 3, |_| {});
    let mut replay = rules.initial_state();
    for &(_, mv) in &played.history {
        replay = rules.apply(&replay, mv).unwrap();
    }
    assert_eq!(replay, played);
}

#[test]
fn placeable_pieces_are_exactly_the_pieces_with_a_legal_move() {
    let rules = rules(StartLayout::Diagonal);
    for seed in 0..6 {
        random_game(&rules, seed, |state| {
            for player in PlayerId::ALL {
                let mut from_moves: Vec<usize> = rules
                    .legal_moves_for(state, player)
                    .iter()
                    .map(|m| usize::from(m.piece))
                    .collect();
                from_moves.dedup();
                assert_eq!(rules.placeable_pieces(state, player), from_moves);
            }
        });
    }
}

#[test]
fn two_player_games_alternate_between_opposite_corners() {
    let rules = Rules::new(RulesConfig::two_player(12));
    let state = rules.initial_state();
    assert_eq!(state.current, PlayerId(0));
    let north = rules.board.start_cells[0];
    let south = rules.board.start_cells[2];
    assert_eq!(
        rotate_clockwise(rotate_clockwise(north, 12), 12),
        south,
        "opposite ends of the diagonal"
    );

    let after = rules
        .apply(&state, Move::Place(rules.legal_moves(&state)[0]))
        .unwrap();
    assert_eq!(after.current, PlayerId(2));
    let after = rules.apply(&after, Move::Pass).unwrap();
    assert_eq!(after.current, PlayerId(0));

    let east = rules.board.start_cells[1];
    assert!(rules.legal_moves_for(&state, PlayerId(1)).is_empty());
    assert_eq!(
        rules.check(&state, PlayerId(1), place(&rules, "polyp", east.x, east.y)),
        Err(MoveError::NotPlaying)
    );
    assert_eq!(
        rules.board.start_owner(east),
        None,
        "unused start cells are free"
    );
}

#[test]
fn a_two_player_game_stalls_after_three_rounds_of_two_passes() {
    let rules = Rules::new(RulesConfig::two_player(12));
    let mut state = rules.initial_state();
    for _ in 0..5 {
        state = rules.apply(&state, Move::Pass).unwrap();
    }
    assert!(!state.is_over());
    state = rules.apply(&state, Move::Pass).unwrap();
    assert_eq!(state.ending, Some(Ending::Stalled));
}

#[test]
fn two_player_games_on_smaller_boards_end_and_keep_legal_moves_exact() {
    for width in [12, 11, 10] {
        let rules = Rules::new(RulesConfig::two_player(width));
        for seed in 0..3 {
            let end = random_game(&rules, seed, |state| {
                if state.is_over() {
                    return;
                }
                for player in [PlayerId(0), PlayerId(2)] {
                    assert_eq!(
                        rules.legal_moves_for(state, player),
                        brute_force_moves(&rules, state, player),
                        "width {width} seed {seed}"
                    );
                }
                assert!(state.history.iter().all(|(p, _)| p.0 % 2 == 0));
            });
            assert!(end.is_over());
            let scores = rules.scores(&end);
            assert_eq!(scores[1] + scores[3], 0);
        }
    }
}

#[test]
fn the_garden_layouts_are_mirrored_across_both_axes() {
    for config in [
        RulesConfig::garden(),
        RulesConfig::garden_xl(),
        RulesConfig::garden_wide(),
    ] {
        check_mirrored(&Rules::new(config));
    }
}

#[test]
fn the_standard_game_is_the_15_wide_garden() {
    let rules = Rules::new(RulesConfig::default());
    assert_eq!(rules.board.width, 15);
    assert_eq!(rules.board.cells().count(), 160);
    assert_eq!(
        (rules.board.rocks.len(), rules.board.pearls.len()),
        (17, 12)
    );
    for start in rules.board.start_cells {
        assert!(rules.board.contains(start) && !rules.board.is_pearl(start));
    }
}

fn check_mirrored(rules: &Rules) {
    let board = &rules.board;
    let last = board.width as i8 - 1;
    let mirror_x = |c: Cell| Cell::new(last - c.x, c.y);
    let mirror_y = |c: Cell| Cell::new(c.x, last - c.y);
    for &rock in &board.rocks {
        assert!(
            board.is_rock(mirror_x(rock)) && board.is_rock(mirror_y(rock)),
            "{rock:?}"
        );
    }
    for &pearl in &board.pearls {
        assert!(board.is_pearl(mirror_x(pearl)) && board.is_pearl(mirror_y(pearl)));
    }
    let starts: BTreeSet<Cell> = board.start_cells.into_iter().collect();
    for &start in &starts {
        assert!(starts.contains(&mirror_x(start)) && starts.contains(&mirror_y(start)));
    }
    assert!(!board.contains(board.rocks[0]), "rocks are not playable");
}

#[test]
fn pearls_add_their_bonus_to_whoever_covers_them() {
    let rules = Rules::new(RulesConfig::garden());
    let end = random_game(&rules, 4, |_| {});
    let mut expected = [0u32; PLAYERS];
    for cell in rules.board.cells() {
        if let Some(owner) = end.owner(&rules.board, cell) {
            expected[owner.index()] += 1;
            if rules.board.is_pearl(cell) {
                expected[owner.index()] += rules.config.pearl_points;
            }
        }
    }
    assert_eq!(rules.scores(&end), expected);
}

#[test]
fn legal_moves_stay_exact_around_rocks() {
    for (config, seeds) in [
        (RulesConfig::garden(), 0..4),
        (RulesConfig::garden_xl(), 0..2),
        (RulesConfig::garden_wide(), 0..2),
    ] {
        check_rocks(&Rules::new(config), seeds);
    }
}

fn check_rocks(rules: &Rules, seeds: std::ops::Range<u64>) {
    for seed in seeds {
        random_game(rules, seed, |state| {
            if state.is_over() {
                return;
            }
            for player in PlayerId::ALL {
                let moves = rules.legal_moves_for(state, player);
                assert_eq!(moves, brute_force_moves(rules, state, player));
                for mv in moves {
                    assert!(rules.cells_of(mv).unwrap().all(|c| !rules.board.is_rock(c)));
                }
            }
        });
    }
}

#[test]
fn distances_lead_to_every_legal_move_and_territory_goes_to_the_closest_player() {
    let rules = Rules::new(RulesConfig::default());
    for seed in 0..4 {
        random_game(&rules, seed, |state| {
            let all: Vec<Vec<Option<u32>>> = PlayerId::ALL
                .iter()
                .map(|&player| rules.distances(state, player))
                .collect();
            for player in PlayerId::ALL {
                let distance = &all[player.index()];
                for placement in rules.legal_moves_for(state, player) {
                    let covered: Vec<Option<u32>> = rules
                        .cells_of(placement)
                        .unwrap()
                        .map(|cell| distance[rules.board.index(cell).unwrap()])
                        .collect();
                    assert!(covered.iter().all(Option::is_some), "{placement:?}");
                    assert!(covered.contains(&Some(0)), "{placement:?}");
                }
                for cell in rules.board.cells() {
                    let i = rules.board.index(cell).unwrap();
                    if let Some(d) = distance[i].filter(|&d| d > 0) {
                        assert!(
                            cell.edge_neighbours().into_iter().any(|n| {
                                rules.board.index(n).and_then(|j| distance[j]) == Some(d - 1)
                            }),
                            "{cell:?} at {d} has no neighbour one step closer"
                        );
                    }
                    if state.owner(&rules.board, cell).is_some() {
                        assert_eq!(distance[i], None);
                    }
                }
            }
            for (i, owner) in rules.territory(state).into_iter().enumerate() {
                let Some(owner) = owner else { continue };
                let mine = all[owner.index()][i].expect("the owner can reach its territory");
                for other in PlayerId::ALL.into_iter().filter(|&p| p != owner) {
                    assert!(all[other.index()][i].is_none_or(|d| d > mine));
                }
            }
        });
    }
}
