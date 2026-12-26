//! Runs Coral Clash bots written in Python in the Monty sandbox.
//!
//! A bot is a Python file that may set `NAME` and `COLOR` and must define `decide(state)`, which
//! returns one of `legal_moves(state)`, a move built with `make_move(state, cells)`, or `PASS`. The game functions (`board`, `legal_moves`,
//! `scores`, `apply`, `growth_cells`, `placeable_pieces`, `distances`, `territory`) run in the Rust engine, so bots can look ahead cheaply:
//! every state they create lives on the host for the duration of the decision.

mod tournament;
mod values;

use std::fmt;
use std::time::Duration;

use coral_rules::{Cell, GameState, Move, MoveError, PLAYERS, Placement, PlayerId, Rules};

use monty::{MontyRun, RunProgress};
use monty_types::{
    CallArgs, CompileOptions, DateTimeSource, ExcType, ExtFunctionResult, MontyException,
    MontyObject, NameLookupResult, ObjectRef, OsFunctionCall, OsPolicy, PrintWriter, RandomSeed,
    RandomStart, ResourceLimits, ResourceTracker, SleepMode,
};
pub use tournament::{
    Agreement, Representative, Standing, Tournament, TournamentGame, pick_representative,
    run_tournament, seatings,
};
use web_time::Instant;

const PRELUDE: &str = include_str!("prelude.py");
const DECIDE_ENTRY: &str = "\
__move = decide(__state)
(_move_tuple(__move), __state.memory)
";
const INFO_ENTRY: &str = "\
try:
    __name = NAME
except NameError:
    __name = None
try:
    __color = COLOR
except NameError:
    __color = None
(__name, __color)
";
const SCRIPT_NAME: &str = "bot.py";
const HOST_FUNCTIONS: [&str; 10] = [
    "_layout",
    "_playout",
    "_board",
    "_legal_moves",
    "_make_move",
    "_scores",
    "_apply",
    "_growth",
    "_placeable",
    "_pieces",
];
const MAX_NAME_CHARS: usize = 24;
/// Default coral colours by seat, used when a bot does not choose one.
/// The code a new bot starts from.
pub const NEW_BOT: &str = include_str!("new_bot.py");

pub const SEAT_COLORS: [[u8; 3]; PLAYERS] = [
    [255, 127, 80],
    [64, 196, 255],
    [190, 120, 255],
    [120, 220, 110],
];

/// Safety limits for one call to `decide`. A turn-based game can afford more time than the Aqua
/// robots; the limit only exists to stop runaway code.
#[derive(Clone, Debug)]
pub struct ScriptLimits {
    pub max_duration: Duration,
    pub max_recursion_depth: usize,
    /// Calls into the game functions per decision.
    pub max_host_calls: usize,
    /// States a decision may create with `apply`.
    pub max_states: usize,
    /// Games a decision may play out with `playout`. Playouts run on the host, outside the
    /// script's time limit, so they need their own cap.
    pub max_playouts: usize,
    pub max_output_bytes: usize,
}

impl Default for ScriptLimits {
    fn default() -> Self {
        Self {
            max_duration: Duration::from_millis(2000),
            max_recursion_depth: 200,
            max_host_calls: 200_000,
            max_states: 50_000,
            max_playouts: 3_000,
            max_output_bytes: 8 * 1024,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptErrorKind {
    Syntax,
    MissingDecide,
    Runtime,
    /// `decide` returned something that is not a legal move, or `NAME`/`COLOR` are malformed.
    InvalidMove,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptError {
    pub kind: ScriptErrorKind,
    pub message: String,
    /// Line in the bot's own code, when the error points at it.
    pub line: Option<u32>,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for ScriptError {}

/// How a bot presents itself: its `NAME` and `COLOR`, when it sets them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotInfo {
    pub name: Option<String>,
    pub color: Option<[u8; 3]>,
}

/// The name and colour shown for a seat in a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    pub name: String,
    pub color: [u8; 3],
}

impl Seat {
    /// The bot's own name and colour, or defaults for the seat.
    pub fn for_bot(info: &BotInfo, seat: PlayerId) -> Seat {
        Seat {
            name: info
                .name
                .clone()
                .unwrap_or_else(|| format!("Bot {}", seat.index() + 1)),
            color: info.color.unwrap_or(SEAT_COLORS[seat.index()]),
        }
    }

    pub fn hex_color(&self) -> String {
        let [r, g, b] = self.color;
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

/// How long a bot took over one turn. It differs every time a game is played, so bots never see it.
#[derive(Clone, Copy, Debug, Default)]
pub struct TurnTime {
    /// Running the bot's own code, which [`ScriptLimits::max_duration`] limits.
    pub bot: Duration,
    /// Inside the game functions the bot called, which that limit leaves out.
    pub game: Duration,
}

impl TurnTime {
    pub fn total(&self) -> Duration {
        self.bot + self.game
    }
}

/// The result of asking a bot for its move.
#[derive(Clone, Debug)]
pub struct Decision {
    /// The move to play. A failing bot passes.
    pub mv: Move,
    /// Everything the bot printed.
    pub output: String,
    pub error: Option<ScriptError>,
    /// `None` when the bot had no legal move and was not asked.
    pub time: Option<TurnTime>,
}

/// One bot's compiled code, its `NAME`/`COLOR`, and the `state.memory` dict it keeps between
/// turns.
#[derive(Clone, Debug)]
pub struct BotScript {
    runner: MontyRun,
    info: BotInfo,
    memory: MontyObject,
    seed: u64,
    limits: ScriptLimits,
    lines: LineMap,
}

impl BotScript {
    pub fn compile(rules: &Rules, source: &str, seed: u64) -> Result<Self, ScriptError> {
        Self::compile_with_limits(rules, source, seed, ScriptLimits::default())
    }

    pub fn compile_with_limits(
        rules: &Rules,
        source: &str,
        seed: u64,
        limits: ScriptLimits,
    ) -> Result<Self, ScriptError> {
        MontyRun::new(
            source.to_string(),
            SCRIPT_NAME,
            Vec::new(),
            CompileOptions::default(),
        )
        .map_err(|exc| LineMap::NONE.error(ScriptErrorKind::Syntax, &exc))?;
        if !source
            .lines()
            .any(|line| line.starts_with("def decide(") || line.starts_with("def decide ("))
        {
            return Err(ScriptError {
                kind: ScriptErrorKind::MissingDecide,
                message: "define a function `decide(state)` that returns a move or PASS".into(),
                line: None,
            });
        }

        let lines = LineMap {
            offset: PRELUDE.lines().count() as u32 + 1,
            source_lines: source.lines().count() as u32,
        };
        let compile = |entry: &str| {
            MontyRun::new(
                format!("{PRELUDE}\n{source}\n{entry}"),
                SCRIPT_NAME,
                input_names(),
                CompileOptions::default(),
            )
            .map_err(|exc| lines.error(ScriptErrorKind::Syntax, &exc))
        };
        let runner = compile(DECIDE_ENTRY)?;
        let info_runner = compile(INFO_ENTRY)?;

        let mut script = Self {
            runner,
            info: BotInfo {
                name: None,
                color: None,
            },
            memory: MontyObject::dict([]),
            seed,
            limits,
            lines,
        };
        let mut host = Host::new(rules, rules.initial_state(), PlayerId(0), None, seed);
        let mut output = String::new();
        let value = script
            .execute(&info_runner, &mut host, MontyObject::none(), &mut output, 0)
            .map_err(|exc| lines.error(ScriptErrorKind::Runtime, &exc))?;
        script.info = read_info(&value)?;
        Ok(script)
    }

    pub fn info(&self) -> &BotInfo {
        &self.info
    }

    /// Asks the bot for its move as `seat` in `state`. With no legal move the bot passes without
    /// being called.
    pub fn decide(
        &mut self,
        rules: &Rules,
        state: &GameState,
        seat: PlayerId,
        seats: &[Seat; PLAYERS],
    ) -> Decision {
        if rules.legal_moves_for(state, seat).is_empty() {
            return Decision {
                mv: Move::Pass,
                output: String::new(),
                error: None,
                time: None,
            };
        }
        let mut host = Host::new(
            rules,
            state.clone(),
            seat,
            Some(seats.clone()),
            self.seed ^ (u64::from(state.turn) << 32),
        );
        let root = host.state_object(0, Some(self.memory.clone()));
        let mut output = String::new();
        let runner = self.runner.clone();
        let started = Instant::now();
        let finished = self.execute(&runner, &mut host, root, &mut output, state.turn);
        let time = Some(TurnTime {
            bot: started.elapsed().saturating_sub(host.time),
            game: host.time,
        });
        let result = finished
            .map_err(|exc| self.lines.error(ScriptErrorKind::Runtime, &exc))
            .and_then(|value| {
                let items = value
                    .as_ref()
                    .items()
                    .filter(|items| items.len() == 2)
                    .ok_or_else(|| invalid("decide() did not finish"))?;
                let memory = items[1].to_owned();
                if memory.as_ref().type_name() == "dict" {
                    self.memory = memory;
                }
                let mv = parse_move(rules, items[0])?;
                if let Move::Place(placement) = mv {
                    rules
                        .check(state, seat, placement)
                        .map_err(|error| invalid(format!("illegal move: {error}")))?;
                }
                Ok(mv)
            });
        match result {
            Ok(mv) => Decision {
                mv,
                output,
                error: None,
                time,
            },
            Err(error) => Decision {
                mv: Move::Pass,
                output,
                error: Some(error),
                time,
            },
        }
    }

    fn execute(
        &self,
        runner: &MontyRun,
        host: &mut Host<'_>,
        state: MontyObject,
        output: &mut String,
        turn: u32,
    ) -> Result<MontyObject, MontyException> {
        let cap = Some(self.limits.max_output_bytes);
        let runner = runner.clone().with_os_policy(OsPolicy {
            datetime: DateTimeSource::Fixed {
                unix_seconds: 0,
                microsecond: 0,
            },
            sleep: SleepMode::Zero,
            random_start: RandomStart::Seed(RandomSeed::Str(format!("{}-{turn}", self.seed))),
            ..OsPolicy::default()
        });
        let tracker = ResourceTracker::new(
            ResourceLimits::default()
                .max_feed_duration(self.limits.max_duration)
                .max_recursion_depth(self.limits.max_recursion_depth)
                .max_suspensions(self.limits.max_host_calls),
        );
        let inputs = std::iter::once(state)
            .chain(HOST_FUNCTIONS.map(|name| MontyObject::function(name, None)))
            .collect();
        let mut progress =
            runner.start(inputs, tracker, PrintWriter::CollectString(output, cap))?;
        let mut calls = 0;
        loop {
            calls += 1;
            if calls > self.limits.max_host_calls {
                return Err(MontyException::new(
                    ExcType::RuntimeError,
                    Some("too many calls to the game functions in one turn".into()),
                ));
            }
            progress = match progress {
                RunProgress::Complete(value) => return Ok(value),
                RunProgress::FunctionCall(call) => {
                    let called = Instant::now();
                    let result = host.call(&call.function_name, &call.args, &self.limits);
                    host.time += called.elapsed();
                    call.resume(result, PrintWriter::CollectString(output, cap))?
                }
                RunProgress::NameLookup(lookup) => lookup.resume(
                    NameLookupResult::Undefined,
                    PrintWriter::CollectString(output, cap),
                )?,
                RunProgress::OsCall(call) => {
                    let result = match &call.function_call {
                        OsFunctionCall::Import(module) => {
                            ExtFunctionResult::NotFound(module.clone())
                        }
                        _ => ExtFunctionResult::Error(MontyException::new(
                            ExcType::PermissionError,
                            Some("bots cannot use files, the clock or the network".into()),
                        )),
                    };
                    call.resume(result, PrintWriter::CollectString(output, cap))?
                }
                RunProgress::ResolveFutures(_) => {
                    return Err(MontyException::new(
                        ExcType::RuntimeError,
                        Some("async code is not supported".into()),
                    ));
                }
            };
        }
    }
}

fn input_names() -> Vec<String> {
    std::iter::once("__state")
        .chain(HOST_FUNCTIONS)
        .map(str::to_string)
        .collect()
}

/// The game states a decision works with. Index 0 is the real position; `apply` adds more.
struct Host<'a> {
    rules: &'a Rules,
    states: Vec<GameState>,
    me: PlayerId,
    seats: Option<[Seat; PLAYERS]>,
    /// Drives `playout`, seeded per bot and turn so games replay exactly.
    random: u64,
    playouts: usize,
    /// Spent in the game functions so far.
    time: Duration,
}

impl<'a> Host<'a> {
    fn new(
        rules: &'a Rules,
        state: GameState,
        me: PlayerId,
        seats: Option<[Seat; PLAYERS]>,
        seed: u64,
    ) -> Self {
        Self {
            rules,
            states: vec![state],
            me,
            seats,
            random: seed,
            playouts: 0,
            time: Duration::ZERO,
        }
    }

    fn below(&mut self, bound: usize) -> usize {
        self.random = self.random.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.random;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % bound as u64) as usize
    }

    /// Plays `state` to the end with a simple policy and returns the final scores.
    fn playout(&mut self, state: &GameState, biggest_only: bool) -> [u32; PLAYERS] {
        let rules = self.rules;
        let mut state = state.clone();
        while !state.is_over() {
            let mut moves = rules.legal_moves(&state);
            if biggest_only {
                let biggest = moves
                    .iter()
                    .map(|m| rules.pieces[usize::from(m.piece)].size)
                    .max();
                moves.retain(|m| Some(rules.pieces[usize::from(m.piece)].size) == biggest);
            }
            let mv = if moves.is_empty() {
                Move::Pass
            } else {
                Move::Place(moves[self.below(moves.len())])
            };
            state = rules.apply(&state, mv).expect("legal move");
        }
        rules.scores(&state)
    }

    fn state_object(&self, id: usize, memory: Option<MontyObject>) -> MontyObject {
        values::state(
            self.rules,
            &self.states[id],
            id,
            self.me,
            self.seats.as_ref(),
            memory,
        )
    }

    fn call(&mut self, name: &str, args: &CallArgs, limits: &ScriptLimits) -> ExtFunctionResult {
        let rules = self.rules;
        if name == "_pieces" {
            return values::pieces(rules).into();
        }
        if name == "_layout" {
            return values::layout(rules).into();
        }
        let Some(id) = args
            .arg(0)
            .and_then(|a| a.as_int())
            .and_then(|i| usize::try_from(i).ok())
            .filter(|&id| id < self.states.len())
        else {
            return error(ExcType::ValueError, "unknown state");
        };
        let seat = args
            .arg(1)
            .and_then(|a| a.as_int())
            .filter(|s| (0..PLAYERS as i64).contains(s))
            .map(|s| PlayerId(s as u8));
        if name == "_playout" {
            if self.playouts >= limits.max_playouts {
                return error(
                    ExcType::RuntimeError,
                    &format!("at most {} playouts per turn", limits.max_playouts),
                );
            }
            let biggest_only = match args.arg(1).and_then(|a| a.as_str()) {
                Some("random") => false,
                Some("biggest") => true,
                _ => {
                    return error(
                        ExcType::ValueError,
                        "playout policy must be \"random\" or \"biggest\"",
                    );
                }
            };
            self.playouts += 1;
            let state = self.states[id].clone();
            let scores = self.playout(&state, biggest_only);
            return MontyObject::list(scores.map(|s| MontyObject::int(i64::from(s)))).into();
        }
        let state = &self.states[id];
        match name {
            "_board" => values::board(rules, state).into(),
            "_scores" => values::scores(rules, state).into(),
            "_legal_moves" => match seat {
                Some(seat) => values::moves(rules, &rules.legal_moves_for(state, seat)).into(),
                None => error(ExcType::ValueError, "player must be 0, 1, 2 or 3"),
            },
            "_make_move" => match seat {
                Some(seat) => match build_move(rules, state, seat, args.arg(2)) {
                    Ok(placement) => values::a_move(rules, placement).into(),
                    Err(message) => error(ExcType::ValueError, &message),
                },
                None => error(ExcType::ValueError, "player must be 0, 1, 2 or 3"),
            },
            "_placeable" => match seat {
                Some(seat) => MontyObject::list(
                    rules
                        .placeable_pieces(state, seat)
                        .into_iter()
                        .map(|i| MontyObject::string(rules.pieces[i].name.clone())),
                )
                .into(),
                None => error(ExcType::ValueError, "player must be 0, 1, 2 or 3"),
            },
            "_growth" => match seat {
                Some(seat) => values::cells(&rules.growth_cells(state, seat)).into(),
                None => error(ExcType::ValueError, "player must be 0, 1, 2 or 3"),
            },
            "_distances" => match seat {
                Some(seat) => {
                    let distance = rules.distances(state, seat);
                    values::grid(rules, |i| distance[i].map(i64::from)).into()
                }
                None => error(ExcType::ValueError, "player must be 0, 1, 2 or 3"),
            },
            "_territory" => {
                let owner = rules.territory(state);
                values::grid(rules, |i| owner[i].map(|p| i64::from(p.0))).into()
            }
            "_apply" => {
                if self.states.len() >= limits.max_states {
                    return error(
                        ExcType::RuntimeError,
                        "too many states created with apply() in one turn",
                    );
                }
                let mv = match args.arg(1).map(|a| parse_move(rules, a)) {
                    Some(Ok(mv)) => mv,
                    Some(Err(e)) => return error(ExcType::ValueError, &e.message),
                    None => return error(ExcType::TypeError, "apply(state, move) needs a move"),
                };
                match rules.apply(state, mv) {
                    Ok(next) => {
                        self.states.push(next);
                        self.state_object(self.states.len() - 1, None).into()
                    }
                    Err(e) => error(ExcType::ValueError, &format!("cannot apply this move: {e}")),
                }
            }
            _ => ExtFunctionResult::NotFound(name.to_string()),
        }
    }
}

fn error(kind: ExcType, message: &str) -> ExtFunctionResult {
    ExtFunctionResult::Error(MontyException::new(kind, Some(message.to_string())))
}

/// The legal placement of `seat` that covers exactly the listed cells, or why there is none.
fn build_move(
    rules: &Rules,
    state: &GameState,
    seat: PlayerId,
    cells: Option<ObjectRef<'_>>,
) -> Result<Placement, String> {
    const HINT: &str = "cells must be a list of (x, y) pairs, like [(2, 2), (3, 2)]";
    let coordinate = |value: &ObjectRef<'_>| value.as_int().ok_or(HINT);
    let cells = cells
        .and_then(|cells| cells.items())
        .ok_or(HINT)?
        .iter()
        .map(|cell| {
            let pair = cell.items().filter(|p| p.len() == 2).ok_or(HINT)?;
            Ok((coordinate(&pair[0])?, coordinate(&pair[1])?))
        })
        .collect::<Result<Vec<_>, &str>>()?;
    let cells = cells
        .into_iter()
        .map(|(x, y)| {
            let on_grid = |v: i64| (0..rules.board.width as i64).contains(&v);
            (on_grid(x) && on_grid(y))
                .then(|| Cell::new(x as i8, y as i8))
                .ok_or(MoveError::OffBoard)
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let placement = rules
        .placement_covering(&cells)
        .ok_or("these cells are not the shape of one of the pieces")?;
    rules
        .check(state, seat, placement)
        .map_err(|e| e.to_string())?;
    Ok(placement)
}

/// Reads `(piece name, orientation, x, y)`, or `None` for a pass.
fn parse_move(rules: &Rules, value: ObjectRef<'_>) -> Result<Move, ScriptError> {
    const HINT: &str =
        "decide() must return a move from legal_moves(state) or make_move(state, cells), or PASS";
    if value.type_name() == "NoneType" {
        return Ok(Move::Pass);
    }
    let items = value
        .items()
        .filter(|items| items.len() == 4)
        .ok_or_else(|| invalid(HINT))?;
    let name = items[0].as_str().ok_or_else(|| invalid(HINT))?;
    let piece = rules
        .pieces
        .iter()
        .position(|p| p.name == name)
        .ok_or_else(|| invalid(format!("there is no piece called {name:?}")))?;
    let number = |i: usize| items[i].as_int().ok_or_else(|| invalid(HINT));
    let (orientation, x, y) = (number(1)?, number(2)?, number(3)?);
    let in_range = |v: i64, lo: i64, hi: i64| (lo..=hi).contains(&v);
    if !in_range(orientation, 0, 255) || !in_range(x, -64, 63) || !in_range(y, -64, 63) {
        return Err(invalid(HINT));
    }
    Ok(Move::Place(Placement {
        piece: piece as u8,
        orientation: orientation as u8,
        x: x as i8,
        y: y as i8,
    }))
}

fn read_info(value: &MontyObject) -> Result<BotInfo, ScriptError> {
    let items = value
        .as_ref()
        .items()
        .filter(|items| items.len() == 2)
        .ok_or_else(|| invalid("could not read NAME and COLOR"))?;
    let name = match items[0].type_name() {
        "NoneType" => None,
        _ => {
            let name = items[0]
                .as_str()
                .ok_or_else(|| invalid("NAME must be a string"))?
                .trim();
            (!name.is_empty()).then(|| name.chars().take(MAX_NAME_CHARS).collect())
        }
    };
    let color = match items[1].type_name() {
        "NoneType" => None,
        _ => Some(
            items[1]
                .as_str()
                .and_then(parse_color)
                .ok_or_else(|| invalid("COLOR must look like \"#ff7f50\""))?,
        ),
    };
    Ok(BotInfo { name, color })
}

fn parse_color(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn invalid(message: impl Into<String>) -> ScriptError {
    ScriptError {
        kind: ScriptErrorKind::InvalidMove,
        message: message.into(),
        line: None,
    }
}

#[derive(Clone, Copy, Debug)]
struct LineMap {
    offset: u32,
    source_lines: u32,
}

impl LineMap {
    /// For errors in the bot's code compiled on its own.
    const NONE: LineMap = LineMap {
        offset: 0,
        source_lines: u32::MAX,
    };

    /// Converts a Monty exception into an error pointing at the bot's own line, skipping frames
    /// in the game's helper code.
    fn error(&self, kind: ScriptErrorKind, exc: &MontyException) -> ScriptError {
        let line = exc
            .traceback()
            .iter()
            .rev()
            .map(|frame| frame.start.line)
            .find(|&line| line > self.offset && line <= self.offset + self.source_lines)
            .map(|line| line - self.offset);
        let message = match exc.message() {
            Some(message) if !message.is_empty() => format!("{}: {message}", exc.exc_type()),
            _ => exc.exc_type().to_string(),
        };
        ScriptError {
            kind,
            message,
            line,
        }
    }
}

/// One turn of a played game.
#[derive(Clone, Debug)]
pub struct Turn {
    pub seat: PlayerId,
    pub decision: Decision,
}

/// Plays a whole game with one bot per seat (by [`PlayerId::index`]) and returns the final state
/// with every turn. Each bot is shown as its own `NAME` and `COLOR`, or its seat's defaults.
pub fn play_game(rules: &Rules, bots: &mut [BotScript; PLAYERS]) -> (GameState, Vec<Turn>) {
    let seats = seats_for(bots);
    let mut state = rules.initial_state();
    let mut turns = Vec::new();
    while !state.is_over() {
        let seat = state.current;
        let decision = bots[seat.index()].decide(rules, &state, seat, &seats);
        state = rules
            .apply(&state, decision.mv)
            .expect("decisions are checked before they are returned");
        turns.push(Turn { seat, decision });
    }
    (state, turns)
}

/// The name and colour shown for each seat. When two seats would look the same, the later one
/// gets its seat's default colour and a number after its name, so every coral stays recognisable.
pub fn seats_for(bots: &[BotScript; PLAYERS]) -> [Seat; PLAYERS] {
    let mut seats: Vec<Seat> = Vec::with_capacity(PLAYERS);
    for seat in PlayerId::ALL {
        let mut shown = Seat::for_bot(bots[seat.index()].info(), seat);
        if seats.iter().any(|s| s.color == shown.color) {
            shown.color = SEAT_COLORS[seat.index()];
        }
        let same_name = seats
            .iter()
            .filter(|s| s.name.starts_with(&shown.name))
            .count();
        if same_name > 0 {
            shown.name = format!("{} ({})", shown.name, same_name + 1);
        }
        seats.push(shown);
    }
    seats.try_into().expect("one seat per player")
}
