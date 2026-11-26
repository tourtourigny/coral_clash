//! Coral Clash viewer: plays a game (or a mini tournament) between four bots and shows it.
//!
//! Natively it runs from the command line (below); built for `wasm32-unknown-unknown` it runs in a
//! web page such as the Ryzome Arcade, drawing into the page's `#bevy-canvas` (see `web.rs`).
//!
//! ```text
//! cargo run --release -- [--seed N] [A.py B.py C.py D.py]
//! cargo run --release -- --tournament [--rounds N] [A.py B.py C.py D.py]
//! cargo run --release -- --screenshot out.png [--turn N] [--delay SECONDS] [--top] [--size WxH] [...]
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
//! The standard reef is the 15-wide garden with rocks and pearls. `--garden-xl` plays the 14-wide
//! garden, `--garden` the 13-wide one, and `--plain` the 12-wide reef without rocks or pearls.
//!
//! Missing bots default to the Drifter, Brute, Pearl Diver and Brute examples.

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    native::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::main();
}
