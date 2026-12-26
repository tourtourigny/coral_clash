//! Line numbers and Python colours for the code editor.
//!
//! Bevy's text box draws all its text in one colour, so its own letters are made transparent
//! and a coloured copy of the code is drawn under them, moved with the box's scroll. Lines
//! do not wrap, so line N of the code is always line N of the copy and of the numbers.

use std::ops::Range;

use bevy::prelude::*;
use bevy::text::EditableText;

use super::{CodeEditor, scroll};

const FONT_SIZE: f32 = 13.0;
const PLAIN: Color = Color::srgb(0.85, 0.93, 0.97);
const LINE_NUMBER: Color = Color::srgb(0.38, 0.5, 0.6);
const GUTTER: f32 = 34.0;

/// What a piece of Python code is, for its colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    Keyword,
    Builtin,
    /// A function or value of the game: `legal_moves`, `PASS`, `NAME`...
    Game,
    /// The name of a function being defined.
    Definition,
    String,
    Comment,
    Number,
}

impl Kind {
    fn color(self) -> Color {
        match self {
            Kind::Plain => PLAIN,
            Kind::Keyword => Color::srgb(0.85, 0.58, 0.97),
            Kind::Builtin => Color::srgb(0.98, 0.8, 0.45),
            Kind::Game => Color::srgb(0.45, 0.78, 1.0),
            Kind::Definition => Color::srgb(0.4, 0.9, 0.85),
            Kind::String => Color::srgb(0.62, 0.9, 0.5),
            Kind::Comment => Color::srgb(0.5, 0.6, 0.68),
            Kind::Number => Color::srgb(1.0, 0.62, 0.45),
        }
    }
}

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

const BUILTINS: &[&str] = &[
    "abs",
    "all",
    "any",
    "bool",
    "dict",
    "enumerate",
    "filter",
    "float",
    "int",
    "isinstance",
    "len",
    "list",
    "map",
    "max",
    "min",
    "print",
    "random",
    "range",
    "reversed",
    "round",
    "set",
    "sorted",
    "str",
    "sum",
    "tuple",
    "zip",
];

const GAME: &[&str] = &[
    "apply",
    "board",
    "growth_cells",
    "legal_moves",
    "make_move",
    "placeable_pieces",
    "playout",
    "scores",
    "COLOR",
    "NAME",
    "PASS",
    "PEARLS",
    "PEARL_POINTS",
    "PIECES",
    "ROCKS",
];

/// Splits `code` into coloured pieces that cover all of it, in order. Neighbouring pieces of
/// the same kind are merged.
pub fn highlight(code: &str) -> Vec<(Range<usize>, Kind)> {
    let mut pieces: Vec<(Range<usize>, Kind)> = Vec::new();
    let mut push = |range: Range<usize>, kind: Kind| match pieces.last_mut() {
        Some((last, last_kind)) if *last_kind == kind && last.end == range.start => {
            last.end = range.end;
        }
        _ => pieces.push((range, kind)),
    };
    let bytes = code.as_bytes();
    let mut after_def = false;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let start = i;
        if c == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            push(start..i, Kind::Comment);
        } else if c == b'"' || c == b'\'' {
            let triple = bytes[i..].starts_with(&[c, c, c]);
            i += if triple { 3 } else { 1 };
            loop {
                if i >= bytes.len() {
                    break;
                }
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                    continue;
                }
                if triple {
                    if bytes[i..].starts_with(&[c, c, c]) {
                        i += 3;
                        break;
                    }
                } else if bytes[i] == c {
                    i += 1;
                    break;
                } else if bytes[i] == b'\n' {
                    break;
                }
                i += 1;
            }
            push(start..i, Kind::String);
        } else if c.is_ascii_digit() {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            push(start..i, Kind::Number);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let kind = if after_def {
                Kind::Definition
            } else if KEYWORDS.contains(&word) {
                Kind::Keyword
            } else if GAME.contains(&word) {
                Kind::Game
            } else if BUILTINS.contains(&word) {
                Kind::Builtin
            } else {
                Kind::Plain
            };
            after_def = word == "def";
            push(start..i, kind);
        } else {
            i += code[i..].chars().next().map_or(1, char::len_utf8);
            if !c.is_ascii_whitespace() {
                after_def = false;
            }
            push(start..i, Kind::Plain);
        }
    }
    pieces
}

#[derive(Component)]
pub(super) struct Colored;

#[derive(Component)]
pub(super) struct LineNumbers;

fn text(value: impl Into<String>, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        },
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

/// The line numbers and the code area with the text box, returning the text box.
pub(super) fn spawn_code_area(pane: &mut ChildSpawnerCommands, editor: impl Bundle) -> Entity {
    pane.spawn(Node {
        width: px(GUTTER),
        height: percent(100),
        overflow: Overflow::clip(),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|gutter| {
        gutter.spawn((
            text("", LINE_NUMBER),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                ..default()
            },
            LineNumbers,
        ));
    });
    let mut editor_entity = Entity::PLACEHOLDER;
    pane.spawn(Node {
        flex_grow: 1.0,
        height: percent(100),
        overflow: Overflow::clip(),
        ..default()
    })
    .with_children(|area| {
        area.spawn((
            text("", PLAIN),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                ..default()
            },
            Pickable::IGNORE,
            Colored,
        ));
        editor_entity = area.spawn(editor).observe(scroll::on_wheel).id();
    });
    editor_entity
}

fn line_numbers(code: &str) -> String {
    let lines = code.split('\n').count();
    (1..=lines)
        .map(|n| format!("{n:>3}"))
        .collect::<Vec<_>>()
        .join("\n")
}

type ColoredCopy<'w, 's> =
    Query<'w, 's, (Entity, &'static mut Node), (With<Colored>, Without<LineNumbers>)>;
type NumberColumn<'w, 's> =
    Query<'w, 's, (&'static mut Text, &'static mut Node), (With<LineNumbers>, Without<Colored>)>;

/// Keeps the coloured copy and the line numbers in step with the code and its scroll.
pub(super) fn sync_code_view(
    mut commands: Commands,
    mut shown: Local<String>,
    editors: Query<(&EditableText, &ComputedNode), With<CodeEditor>>,
    mut colored: ColoredCopy,
    mut numbers: NumberColumn,
) {
    let Ok((editor, computed)) = editors.single() else {
        return;
    };
    let offset = editor.viewport.offset * computed.inverse_scale_factor;
    let code = editor.editor().raw_text();

    if let Ok((entity, mut node)) = colored.single_mut() {
        node.left = px(-offset.x);
        node.top = px(-offset.y);
        if *shown != code {
            commands.entity(entity).despawn_children();
            commands.entity(entity).with_children(|spans| {
                for (range, kind) in highlight(code) {
                    spans.spawn((
                        TextSpan::new(&code[range]),
                        TextFont {
                            font_size: FontSize::Px(FONT_SIZE),
                            ..default()
                        },
                        TextColor(kind.color()),
                    ));
                }
            });
        }
    }
    if let Ok((mut text, mut node)) = numbers.single_mut() {
        node.top = px(-offset.y);
        if *shown != code {
            text.0 = line_numbers(code);
        }
    }
    if *shown != code {
        code.clone_into(&mut shown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(&str, Kind)> {
        highlight(code)
            .into_iter()
            .map(|(range, kind)| (&code[range], kind))
            .filter(|(text, _)| !text.trim().is_empty())
            .collect()
    }

    #[test]
    fn pieces_cover_the_whole_code_in_order() {
        let code = "def decide(state):\n    s = 'é' # ça\n    return PASS\n";
        let pieces = highlight(code);
        let mut at = 0;
        for (range, _) in &pieces {
            assert_eq!(range.start, at);
            at = range.end;
        }
        assert_eq!(at, code.len());
    }

    #[test]
    fn python_and_game_words_get_their_colours() {
        assert_eq!(
            kinds("def decide(state):\n    return max(legal_moves(state), key=f)  # big\n"),
            [
                ("def", Kind::Keyword),
                ("decide", Kind::Definition),
                ("(state):\n    ", Kind::Plain),
                ("return", Kind::Keyword),
                ("max", Kind::Builtin),
                ("(", Kind::Plain),
                ("legal_moves", Kind::Game),
                ("(state), key=f)  ", Kind::Plain),
                ("# big", Kind::Comment),
            ]
        );
    }

    #[test]
    fn strings_numbers_and_triple_quotes() {
        assert_eq!(
            kinds("NAME = \"Reef \\\"Raider\\\"\"\nx = 3.5\n'''two\nlines'''"),
            [
                ("NAME", Kind::Game),
                (" = ", Kind::Plain),
                ("\"Reef \\\"Raider\\\"\"", Kind::String),
                ("\nx = ", Kind::Plain),
                ("3.5", Kind::Number),
                ("'''two\nlines'''", Kind::String),
            ]
        );
    }

    #[test]
    fn one_number_per_line() {
        assert_eq!(line_numbers("a\nb\n"), "  1\n  2\n  3");
    }
}
