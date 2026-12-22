use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bevy::prelude::*;
use coral_rules::{GameState, Move, PLAYERS, PlayerId, Rules};
use coral_script::{
    Agreement, BotScript, ScriptError, Seat, Standing, Turn, run_tournament, seats_for,
};

/// Turns shown per second at each speed key.
pub const SPEEDS: [f32; 4] = [1.0, 2.0, 4.0, 8.0];

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A finished game shown turn by turn: every state is kept, so stepping back and forth is free.
#[derive(Resource)]
pub struct Replay {
    /// Different for every replay, so the view can tell when a new game replaced the old one.
    pub id: u64,
    pub rules: Rules,
    pub seats: [Seat; PLAYERS],
    pub turns: Vec<Turn>,
    /// `states[i]` is the game after `i` turns; `states[0]` is the empty reef.
    pub states: Vec<GameState>,
    /// How many turns are shown.
    pub cursor: usize,
    pub playing: bool,
    pub speed: f32,
    timer: f32,
    /// Set when the replay comes from a mini tournament.
    pub tournament: Option<TournamentSummary>,
}

/// What a mini tournament adds to its example game.
#[derive(Clone, Debug)]
pub struct TournamentSummary {
    pub games: usize,
    pub game_number: usize,
    pub standings: Vec<Standing>,
    /// Names by entrant, matching [`Standing::entrant`].
    pub names: [String; PLAYERS],
    pub colors: [[u8; 3]; PLAYERS],
    pub agreement: String,
    /// The average score over every game of the bot in each seat of the game shown.
    pub seat_averages: [f64; PLAYERS],
}

/// Plays `rounds` games for every seating of the four bots and returns the most typical one as a
/// replay, with the averages. Fails with the entrant whose bot does not compile.
pub fn tournament_replay(
    rules: Rules,
    sources: &[String; PLAYERS],
    rounds: u32,
    seed: u64,
) -> Result<Replay, (usize, ScriptError)> {
    let tournament = run_tournament(&rules, sources, rounds, seed)?;
    let game = &tournament.games[tournament.representative.game];
    let bots = PlayerId::ALL.map(|seat| {
        BotScript::compile(&rules, &sources[game.seating[seat.index()]], game.seed)
            .expect("compiled in the tournament")
    });
    let seats = seats_for(&bots);
    let entrant_bots: [BotScript; PLAYERS] = std::array::from_fn(|e| {
        BotScript::compile(&rules, &sources[e], seed).expect("compiled in the tournament")
    });
    let colors = seats_for(&entrant_bots).map(|s| s.color);
    let agreement = match tournament.representative.agreement {
        Agreement::Exact => "ended in exactly the order of the averages".to_string(),
        Agreement::AdjacentTie { above, below } => format!(
            "ended in the order of the averages, except {} and {} tied",
            tournament.names[above], tournament.names[below]
        ),
        Agreement::Closest { .. } => {
            "is the closest to the order of the averages (none matched it)".to_string()
        }
    };
    let average_of = |entrant: usize| {
        tournament
            .standings
            .iter()
            .find(|s| s.entrant == entrant)
            .map_or(0.0, |s| s.average)
    };
    let seat_averages = game.seating.map(average_of);
    let mut replay = Replay::new(rules, seats, game.turns.clone());
    replay.tournament = Some(TournamentSummary {
        games: tournament.games.len(),
        game_number: game.number,
        standings: tournament.standings.clone(),
        names: tournament.names.clone(),
        colors,
        agreement,
        seat_averages,
    });
    Ok(replay)
}

impl Replay {
    pub fn new(rules: Rules, seats: [Seat; PLAYERS], turns: Vec<Turn>) -> Self {
        let mut states = vec![rules.initial_state()];
        for turn in &turns {
            let next = rules
                .apply(states.last().expect("initial state"), turn.decision.mv)
                .expect("recorded moves are legal");
            states.push(next);
        }
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            rules,
            seats,
            turns,
            states,
            cursor: 0,
            playing: true,
            speed: SPEEDS[0],
            timer: 0.0,
            tournament: None,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.states[self.cursor]
    }

    pub fn last_turn(&self) -> Option<&Turn> {
        self.cursor.checked_sub(1).map(|i| &self.turns[i])
    }

    /// How long the bot of `seat` took on its last turn shown, and on its slowest one so far.
    /// `None` until it has been asked for a move.
    pub fn turn_times(&self, seat: PlayerId) -> Option<(Duration, Duration)> {
        let times = self.turns[..self.cursor]
            .iter()
            .filter(|turn| turn.seat == seat)
            .filter_map(|turn| turn.decision.time)
            .map(|time| time.total());
        Some((times.clone().next_back()?, times.max()?))
    }

    pub fn at_end(&self) -> bool {
        self.cursor == self.turns.len()
    }

    pub fn step(&mut self, forward: bool) {
        if forward && !self.at_end() {
            self.cursor += 1;
        } else if !forward && self.cursor > 0 {
            self.cursor -= 1;
        }
        self.timer = 0.0;
    }

    /// Jumps to the end of the game, or the start.
    pub fn jump(&mut self, to_end: bool) {
        self.cursor = if to_end { self.turns.len() } else { 0 };
        self.timer = 0.0;
    }

    fn advance(&mut self, seconds: f32) {
        if !self.playing {
            return;
        }
        if self.at_end() {
            self.playing = false;
            return;
        }
        self.timer += seconds * self.speed;
        while self.timer >= 1.0 && !self.at_end() {
            self.timer -= 1.0;
            self.cursor += 1;
            // Passes go by quickly: only placements are worth watching.
            while !self.at_end() && self.turns[self.cursor].decision.mv == Move::Pass {
                self.cursor += 1;
            }
        }
    }

    pub fn scores(&self) -> [u32; PLAYERS] {
        self.rules.scores(self.state())
    }

    /// Seats ordered by score, best first.
    pub fn ranking(&self) -> Vec<PlayerId> {
        let scores = self.scores();
        let mut order = PlayerId::ALL.to_vec();
        order.sort_by(|a, b| scores[b.index()].cmp(&scores[a.index()]));
        order
    }
}

/// A turn's time as players read it: `<1 ms`, `45 ms` or `1.25 s`.
pub fn format_time(time: Duration) -> String {
    match time.as_millis() {
        0 => "<1 ms".into(),
        ms @ 1..100 => format!("{ms} ms"),
        _ => format!("{:.2} s", time.as_secs_f64()),
    }
}

/// Whether the view reacts to the keyboard and the mouse. Turned off while the player types in the
/// bot editor or points at it.
#[derive(Resource, Clone, Copy)]
pub struct ViewInput {
    pub keyboard: bool,
    pub pointer: bool,
}

impl Default for ViewInput {
    fn default() -> Self {
        Self {
            keyboard: true,
            pointer: true,
        }
    }
}

/// Logical pixels on the right of the window covered by a side panel; the view keeps clear of them.
#[derive(Resource, Clone, Copy, Default)]
pub struct SidePanel {
    pub width: f32,
}

pub fn keyboard_enabled(input: Res<ViewInput>) -> bool {
    input.keyboard
}

pub fn advance_replay(time: Res<Time>, mut replay: ResMut<Replay>) {
    replay.advance(time.delta_secs());
}

pub fn replay_controls(keys: Res<ButtonInput<KeyCode>>, mut replay: ResMut<Replay>) {
    if keys.just_pressed(KeyCode::Space) {
        if replay.at_end() {
            replay.jump(false);
        }
        replay.playing = !replay.playing;
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        replay.playing = false;
        replay.step(true);
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        replay.playing = false;
        replay.step(false);
    }
    if keys.just_pressed(KeyCode::Home) || keys.just_pressed(KeyCode::KeyR) {
        replay.jump(false);
        replay.playing = keys.just_pressed(KeyCode::KeyR);
    }
    if keys.just_pressed(KeyCode::End) {
        replay.jump(true);
        replay.playing = false;
    }
    for (key, speed) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .into_iter()
    .zip(SPEEDS)
    {
        if keys.just_pressed(key) {
            replay.speed = speed;
        }
    }
}
