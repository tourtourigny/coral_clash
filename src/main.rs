//! Coral Clash viewer: plays a game (or a mini tournament) between four bots and shows it.
//!
//! ```text
//! cargo run --release -- [--seed N] [A.py B.py C.py D.py]
//! cargo run --release -- --tournament [--rounds N] [A.py B.py C.py D.py]
//! cargo run --release -- --screenshot out.png [--turn N] [--delay SECONDS] [--top] [...]
//! ```
//!
//! `E` (or the menu on the right) opens the bot editor: every example bot and every bot file given
//! on the command line, a code editor, seat buttons and a match runner. `--editor` starts with it
//! open.
//!
//! In the editor, a team's join code gives access to the team's bots, saved online with every
//! version kept. `CORAL_SESSION_FILE=other.json` runs a second copy as another player, to try
//! teamwork on one computer.
//!
//! The standard reef is the 14-wide garden with rocks and pearls. `--garden` plays the 13-wide
//! garden and `--plain` the 12-wide reef without rocks or pearls.
//!
//! Missing bots default to the Drifter, Brute, Pearl Diver and Brute examples.

use std::process::ExitCode;

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{ExitCondition, WindowResolution};
use coral_rules::{PLAYERS, PlayerId, Rules, RulesConfig};
use coral_script::{Agreement, BotScript, play_game, run_tournament, seats_for};
use coral_view::{
    BotEditorPlugin, BotLibrary, CoralViewPlugin, EditorStartsOpen, LibraryBot, OrbitCamera,
    Replay, SupabasePlugin, TournamentSummary,
};

const DEFAULT_BOTS: [&str; PLAYERS] = [
    "bots/level1_drifter.py",
    "bots/level2_brute.py",
    "bots/basic_pearl_diver.py",
    "bots/level2_brute.py",
];
const SCREENSHOT_SIZE: (u32, u32) = (1500, 900);

struct Options {
    seed: u64,
    tournament: bool,
    rounds: u32,
    files: Vec<String>,
    screenshot: Option<String>,
    turn: Option<usize>,
    delay: f32,
    top: bool,
    garden: bool,
    plain: bool,
    editor: bool,
}

fn options() -> Options {
    let mut options = Options {
        seed: 1,
        tournament: false,
        rounds: 1,
        files: Vec::new(),
        screenshot: None,
        turn: None,
        delay: 1.0,
        top: false,
        garden: false,
        plain: false,
        editor: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut number = || args.next().and_then(|s| s.parse::<f64>().ok());
        match arg.as_str() {
            "--seed" => options.seed = number().map_or(options.seed, |n| n as u64),
            "--tournament" => options.tournament = true,
            "--rounds" => options.rounds = number().map_or(options.rounds, |n| n as u32),
            "--screenshot" => options.screenshot = args.next(),
            "--turn" => options.turn = number().map(|n| n as usize),
            "--delay" => options.delay = number().map_or(options.delay, |n| n as f32),
            "--top" => options.top = true,
            "--garden" => options.garden = true,
            "--plain" => options.plain = true,
            "--editor" => options.editor = true,
            _ => options.files.push(arg),
        }
    }
    options
}

fn bot_name(path: &str) -> &str {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
}

fn build_replay(options: &Options) -> Result<(Replay, BotLibrary), String> {
    let paths: [String; PLAYERS] = std::array::from_fn(|i| {
        options
            .files
            .get(i)
            .cloned()
            .unwrap_or_else(|| DEFAULT_BOTS[i].to_string())
    });
    let mut sources = Vec::new();
    for path in &paths {
        sources.push(std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?);
    }
    let sources: [String; PLAYERS] = sources.try_into().expect("four bots");
    // Bot files named on the command line join the editor's list; the defaults are already in it.
    let extra = paths
        .iter()
        .zip(&sources)
        .take(options.files.len())
        .map(|(path, source)| LibraryBot::new(bot_name(path), source.clone()))
        .collect();
    let library = BotLibrary::new(extra, std::array::from_fn(|i| bot_name(&paths[i])));
    let rules = Rules::new(if options.plain {
        RulesConfig::plain()
    } else if options.garden {
        RulesConfig::garden()
    } else {
        RulesConfig::default()
    });

    if options.tournament {
        let tournament = run_tournament(&rules, &sources, options.rounds, options.seed)
            .map_err(|(entrant, e)| format!("{}: {e}", paths[entrant]))?;
        let game = &tournament.games[tournament.representative.game];
        let bots = PlayerId::ALL.map(|seat| {
            BotScript::compile(&rules, &sources[game.seating[seat.index()]], game.seed)
                .expect("compiled in the tournament")
        });
        let seats = seats_for(&bots);
        let entrant_bots: [BotScript; PLAYERS] = std::array::from_fn(|e| {
            BotScript::compile(&rules, &sources[e], options.seed).expect("compiled")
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
        let mut replay = Replay::new(rules, seats, game.turns.clone());
        replay.tournament = Some(TournamentSummary {
            games: tournament.games.len(),
            game_number: game.number,
            standings: tournament.standings.clone(),
            names: tournament.names.clone(),
            colors,
            agreement,
        });
        Ok((replay, library))
    } else {
        let mut bots: Vec<BotScript> = Vec::new();
        for seat in PlayerId::ALL {
            let source = &sources[seat.index()];
            let bot = BotScript::compile(&rules, source, options.seed + u64::from(seat.0))
                .map_err(|e| format!("{}: {e}", paths[seat.index()]))?;
            bots.push(bot);
        }
        let mut bots: [BotScript; PLAYERS] = bots.try_into().expect("four bots");
        let seats = seats_for(&bots);
        let (_, turns) = play_game(&rules, &mut bots);
        Ok((Replay::new(rules, seats, turns), library))
    }
}

/// Renders offscreen into this image and saves it, so screenshots work without a display.
#[derive(Resource)]
struct ScreenshotRequest {
    path: String,
    image: Handle<Image>,
    delay: f32,
    taken: Option<f32>,
}

fn main() -> ExitCode {
    let options = options();
    let (mut replay, library) = match build_replay(&options) {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let window = if options.screenshot.is_some() {
        replay.playing = false;
        replay.cursor = options
            .turn
            .unwrap_or(replay.turns.len())
            .min(replay.turns.len());
        WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        }
    } else {
        WindowPlugin {
            primary_window: Some(Window {
                title: "Coral Clash".to_string(),
                resolution: WindowResolution::new(1500, 900),
                ..default()
            }),
            ..default()
        }
    };

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(window))
        .insert_resource(replay)
        .insert_resource(library)
        .insert_resource(EditorStartsOpen(options.editor))
        .add_plugins((CoralViewPlugin, BotEditorPlugin));

    if options.screenshot.is_none() {
        app.add_plugins(SupabasePlugin::default());
    }
    if let Some(path) = options.screenshot {
        let (width, height) = SCREENSHOT_SIZE;
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                width,
                height,
                TextureFormat::Rgba8UnormSrgb,
                None,
            ));
        let top = options.top;
        app.insert_resource(ScreenshotRequest {
            path,
            image,
            delay: options.delay,
            taken: None,
        })
        .add_systems(
            PostStartup,
            move |mut commands: Commands,
                  request: Res<ScreenshotRequest>,
                  mut cameras: Query<(Entity, &mut OrbitCamera)>| {
                for (entity, mut camera) in &mut cameras {
                    if top {
                        *camera = OrbitCamera::TOP_DOWN;
                    }
                    commands
                        .entity(entity)
                        .insert(RenderTarget::Image(request.image.clone().into()));
                }
            },
        )
        .add_systems(Update, take_screenshot);
    }
    app.run();
    ExitCode::SUCCESS
}

fn take_screenshot(
    mut commands: Commands,
    time: Res<Time>,
    mut request: ResMut<ScreenshotRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = time.elapsed_secs();
    match request.taken {
        None if now >= request.delay => {
            commands
                .spawn(Screenshot::image(request.image.clone()))
                .observe(save_to_disk(request.path.clone()));
            request.taken = Some(now);
        }
        Some(taken) if now >= taken + 0.5 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
