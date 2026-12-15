//! The bot guide of the editor ("How to write a bot"): a first bot, the rules, the pieces, moves,
//! the board, debugging with print, ways to build a better bot, the example bots, and every
//! function and value.
//! The example outputs are what the game really prints. The guide is in English and in French,
//! with the same blocks in the same order.

use bevy::prelude::*;
use coral_rules::standard_pieces;

use super::{Action, EditorState, button, scroll};

const HEADING: Color = Color::srgb(1.0, 0.85, 0.55);
const BODY: Color = Color::srgb(0.82, 0.9, 0.95);
const CODE: Color = Color::srgb(0.65, 0.95, 0.75);
const CODE_BACKGROUND: Color = Color::srgb(0.01, 0.04, 0.08);
const BLOCK_BACKGROUND: Color = Color::srgb(0.04, 0.1, 0.16);
const OUTPUT: Color = Color::srgb(0.92, 0.95, 0.97);
const OUTPUT_BORDER: Color = Color::srgb(0.3, 0.62, 0.68);
const NAME: Color = Color::srgb(0.6, 0.85, 1.0);
const RETURNS: Color = Color::srgb(0.98, 0.8, 0.45);
const PIECE: Color = Color::srgb(1.0, 0.5, 0.38);
const DIM: Color = Color::srgb(0.55, 0.7, 0.8);

enum Block {
    Heading(&'static str),
    Paragraph(&'static str),
    Code(&'static str),
    /// What the code above prints, as the console shows it.
    Output(&'static str),
    /// A function or value: how to write it, what it gives back, then what it does.
    Item(&'static str, &'static str, &'static str),
    /// Every piece, drawn.
    Pieces,
}

use Block::{Code, Heading, Item, Output, Paragraph, Pieces};

mod english;
mod french;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    #[default]
    English,
    French,
}

fn pages(language: Language) -> &'static [Block] {
    match language {
        Language::English => english::PAGES,
        Language::French => french::PAGES,
    }
}

/// The guide's own words around the blocks: above an output, and before what a function gives.
fn labels(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::English => ("Output", "gives:"),
        Language::French => ("Résultat", "donne :"),
    }
}

#[derive(Component)]
pub(super) struct HelpPane;

/// The scrolling column the blocks of the guide go in.
#[derive(Component)]
pub(super) struct HelpPages;

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// Every piece as small squares, with its name and size.
fn spawn_pieces(pages: &mut ChildSpawnerCommands) {
    const CELL: f32 = 11.0;
    pages
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(14),
            row_gap: px(10),
            ..default()
        })
        .with_children(|gallery| {
            for piece in standard_pieces() {
                let width = piece.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
                let height = piece.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
                gallery
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        min_width: px(58),
                        ..default()
                    })
                    .with_children(|card| {
                        card.spawn(Node {
                            width: px(f32::from(width) * CELL),
                            height: px(f32::from(height) * CELL),
                            ..default()
                        })
                        .with_children(|shape| {
                            for &(x, y) in &piece.cells {
                                shape.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(f32::from(x) * CELL),
                                        top: px(f32::from(y) * CELL),
                                        width: px(CELL - 1.0),
                                        height: px(CELL - 1.0),
                                        border_radius: BorderRadius::all(px(2)),
                                        ..default()
                                    },
                                    BackgroundColor(PIECE),
                                ));
                            }
                        });
                        card.spawn(text(
                            &format!("{} ({})", piece.name, piece.size()),
                            12.0,
                            BODY,
                        ));
                    });
            }
        });
}

fn spawn_block(pages: &mut ChildSpawnerCommands, block: &Block, language: Language) {
    let (output_label, gives) = labels(language);
    match block {
        Heading(title) => {
            pages.spawn((
                Node {
                    margin: UiRect::top(px(10)),
                    ..default()
                },
                children![text(title, 17.0, HEADING)],
            ));
        }
        Paragraph(body) => {
            pages.spawn(text(body, 13.0, BODY));
        }
        Code(code) => {
            pages.spawn((
                Node {
                    padding: UiRect::all(px(8)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(BLOCK_BACKGROUND),
                children![text(code, 12.0, CODE)],
            ));
        }
        Output(output) => {
            pages.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    padding: UiRect::all(px(8)),
                    border: UiRect::left(px(3)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BorderColor::all(OUTPUT_BORDER),
                BackgroundColor(BLOCK_BACKGROUND),
                children![text(output_label, 11.0, DIM), text(output, 12.0, OUTPUT)],
            ));
        }
        Item(name, returns, body) => {
            pages
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                })
                .with_children(|item| {
                    item.spawn(Node {
                        column_gap: px(8),
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(text(name, 13.0, NAME));
                        if !returns.is_empty() {
                            line.spawn(text(&format!("{gives} {returns}"), 12.0, RETURNS));
                        }
                    });
                    item.spawn(text(body, 13.0, BODY));
                });
        }
        Pieces => spawn_pieces(pages),
    }
}

/// The guide with its language buttons and scroll bar, hidden until opened.
pub(super) fn spawn_help(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(6)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(CODE_BACKGROUND),
            HelpPane,
        ))
        .with_children(|pane| {
            pane.spawn(Node {
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(4),
                padding: UiRect {
                    top: px(8),
                    right: px(20),
                    ..default()
                },
                ..default()
            })
            .with_children(|row| {
                row.spawn(button(
                    Action::Language(Language::English),
                    "EN",
                    Color::WHITE,
                ));
                row.spawn(button(
                    Action::Language(Language::French),
                    "FR",
                    Color::WHITE,
                ));
            });
            pane.spawn(Node {
                flex_grow: 1.0,
                min_height: px(0),
                ..default()
            })
            .with_children(|body| {
                let pages = body
                    .spawn((
                        Node {
                            width: percent(100),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(7),
                            padding: UiRect {
                                left: px(12),
                                right: px(20),
                                top: px(2),
                                bottom: px(14),
                            },
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollPosition::default(),
                        HelpPages,
                    ))
                    .observe(scroll::on_wheel)
                    .id();
                body.spawn(scroll::scroll_bar(pages)).with_children(|bar| {
                    bar.spawn(scroll::thumb()).observe(scroll::on_thumb_drag);
                });
            });
        });
}

/// Fills the guide in the chosen language, and again whenever it changes.
pub(super) fn show_pages(
    mut commands: Commands,
    state: Res<EditorState>,
    mut shown: Local<Option<Language>>,
    pages: Query<Entity, With<HelpPages>>,
) {
    let Ok(pages) = pages.single() else {
        *shown = None;
        return;
    };
    if *shown == Some(state.language) {
        return;
    }
    let language = state.language;
    commands
        .entity(pages)
        .despawn_children()
        .with_children(|pages| {
            for block in self::pages(language) {
                spawn_block(pages, block, language);
            }
        });
    *shown = Some(language);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn without_comments(code: &str) -> String {
        code.lines()
            .map(|line| line.split(" #").next().unwrap_or("").trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn every_example_bot_in_the_guide_plays_a_game_without_errors() {
        use coral_rules::{PLAYERS, Rules, RulesConfig};
        use coral_script::{BotScript, play_game};

        let rules = Rules::new(RulesConfig::default());
        let examples = english::PAGES.iter().filter_map(|block| match block {
            Code(code) if code.contains("def decide") => Some(*code),
            _ => None,
        });
        let mut checked = 0;
        for example in examples {
            let source = format!("import random\n\n{example}\n");
            let mut bots: [BotScript; PLAYERS] = std::array::from_fn(|seat| {
                BotScript::compile(&rules, &source, seat as u64)
                    .unwrap_or_else(|e| panic!("{e}\n{example}"))
            });
            let (state, turns) = play_game(&rules, &mut bots);
            assert!(state.is_over());
            for turn in &turns {
                assert_eq!(turn.decision.error, None, "{example}");
            }
            checked += 1;
        }
        assert!(checked >= 5, "found {checked} examples");
    }

    #[test]
    fn both_languages_have_the_same_blocks_code_and_outputs() {
        let (english, french) = (english::PAGES, french::PAGES);
        assert_eq!(english.len(), french.len());
        for (i, pair) in english.iter().zip(french).enumerate() {
            match pair {
                (Heading(_), Heading(_)) | (Paragraph(_), Paragraph(_)) | (Pieces, Pieces) => {}
                (Code(en), Code(fr)) => {
                    assert_eq!(without_comments(en), without_comments(fr), "block {i}");
                }
                (Output(en), Output(fr)) => assert_eq!(en, fr, "block {i}"),
                (Item(en, _, _), Item(fr, _, _)) => {
                    let numbered_idea = |name: &str| {
                        name.split_once(". ")
                            .is_some_and(|(n, _)| n.parse::<u8>().is_ok())
                    };
                    if !numbered_idea(en) {
                        assert_eq!(en, fr, "block {i}");
                    }
                }
                _ => panic!("block {i} is a different kind of block in French"),
            }
        }
    }
}
