//! Mouse-wheel scrolling and a draggable scroll bar for the code editor (a scrolling text box) and
//! the help pages (a scrolling UI node). The bar only shows when there is more to see.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::{Drag, Pointer, Scroll};
use bevy::prelude::*;
use bevy::text::{EditableText, TextLayoutInfo};
use bevy::ui::widget::TextScroll;

/// Logical pixels scrolled per wheel notch.
const LINE_SCROLL: f32 = 48.0;
const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.06);
const THUMB: Color = Color::srgba(0.75, 0.85, 0.95, 0.45);

/// A scroll bar track, scrolling `target`.
#[derive(Component)]
pub(super) struct ScrollBar {
    pub target: Entity,
}

#[derive(Component)]
pub(super) struct ScrollThumb;

/// Where the wheel or the bar left a text box, kept until its text or cursor changes: Bevy keeps
/// scrolling a focused text box back to its cursor line otherwise.
#[derive(Component)]
pub(super) struct HeldScroll {
    offset: f32,
    text_len: usize,
    cursor: usize,
}

fn text_and_cursor(text: &EditableText) -> (usize, usize) {
    let editor = text.editor();
    (
        editor.raw_text().len(),
        editor.raw_selection().focus().index(),
    )
}

type TextPanes<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut TextScroll,
        &'static TextLayoutInfo,
        &'static ComputedNode,
    ),
>;
type NodePanes<'w, 's> =
    Query<'w, 's, (&'static mut ScrollPosition, &'static ComputedNode), Without<TextLayoutInfo>>;

/// Offset, content height and view height of a scrolling pane, in physical pixels.
fn metrics(entity: Entity, texts: &TextPanes, nodes: &NodePanes) -> Option<(f32, f32, f32)> {
    if let Ok((scroll, info, node)) = texts.get(entity) {
        return Some((scroll.0.y, info.size.y, node.content_box().size().y));
    }
    let (_, node) = nodes.get(entity).ok()?;
    Some((node.scroll_position.y, node.content_size.y, node.size.y))
}

/// Scrolls `entity` by `delta` physical pixels, within its content.
fn scroll_by(
    entity: Entity,
    delta: f32,
    texts: &mut TextPanes,
    nodes: &mut NodePanes,
    editables: &Query<&EditableText>,
    commands: &mut Commands,
) {
    let Some((offset, content, view)) = metrics(entity, texts, nodes) else {
        return;
    };
    let wanted = (offset + delta)
        .clamp(0.0, (content - view).max(0.0))
        .floor();
    if let Ok((mut scroll, _, _)) = texts.get_mut(entity) {
        scroll.0.y = wanted;
        if let Ok(text) = editables.get(entity) {
            let (text_len, cursor) = text_and_cursor(text);
            commands.entity(entity).insert(HeldScroll {
                offset: wanted,
                text_len,
                cursor,
            });
        }
    } else if let Ok((mut position, node)) = nodes.get_mut(entity) {
        position.0.y = wanted * node.inverse_scale_factor;
    }
}

/// The track and thumb to put beside `target`, inside a parent it fills.
pub(super) fn scroll_bar(target: Entity) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: px(4),
            bottom: px(4),
            right: px(2),
            width: px(8),
            border_radius: BorderRadius::all(px(4)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(TRACK),
        ScrollBar { target },
    )
}

pub(super) fn thumb() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(THUMB),
        ScrollThumb,
    )
}

/// Wheel scrolling, for observers on a scrolling pane (events from its children bubble up).
pub(super) fn on_wheel(
    mut event: On<Pointer<Scroll>>,
    mut commands: Commands,
    mut texts: TextPanes,
    mut nodes: NodePanes,
    editables: Query<&EditableText>,
) {
    let target = event.entity;
    let scale = texts
        .get(target)
        .map(|(_, _, n)| n.inverse_scale_factor)
        .or_else(|_| nodes.get(target).map(|(_, n)| n.inverse_scale_factor))
        .map_or(1.0, |inverse| 1.0 / inverse);
    let lines = match event.unit {
        MouseScrollUnit::Line => event.y * LINE_SCROLL,
        MouseScrollUnit::Pixel => event.y,
    };
    scroll_by(
        target,
        -lines * scale,
        &mut texts,
        &mut nodes,
        &editables,
        &mut commands,
    );
    event.propagate(false);
}

/// Dragging the thumb scrolls its pane by the same share of the content.
pub(super) fn on_thumb_drag(
    mut event: On<Pointer<Drag>>,
    mut commands: Commands,
    parents: Query<&ChildOf, With<ScrollThumb>>,
    bars: Query<(&ScrollBar, &ComputedNode)>,
    mut texts: TextPanes,
    mut nodes: NodePanes,
    editables: Query<&EditableText>,
) {
    event.propagate(false);
    let Ok(parent) = parents.get(event.entity) else {
        return;
    };
    let Ok((bar, track)) = bars.get(parent.parent()) else {
        return;
    };
    let Some((_, content, _)) = metrics(bar.target, &texts, &nodes) else {
        return;
    };
    let track_height = track.size.y.max(1.0);
    let delta = event.delta.y / track.inverse_scale_factor * content / track_height;
    scroll_by(
        bar.target,
        delta,
        &mut texts,
        &mut nodes,
        &editables,
        &mut commands,
    );
}

/// Puts held text boxes back where the wheel left them, until their text or cursor changes.
pub(super) fn hold_scroll(
    mut commands: Commands,
    mut held: Query<(Entity, &HeldScroll, &EditableText, &mut TextScroll)>,
) {
    for (entity, hold, text, mut scroll) in &mut held {
        if text_and_cursor(text) == (hold.text_len, hold.cursor) {
            if scroll.0.y != hold.offset {
                scroll.0.y = hold.offset;
            }
        } else {
            commands.entity(entity).remove::<HeldScroll>();
        }
    }
}

/// Shows each bar when its pane has more than fits, sized and placed to match.
pub(super) fn update_scroll_bars(
    mut bars: Query<(&ScrollBar, &Children, &mut Node), Without<ScrollThumb>>,
    mut thumbs: Query<&mut Node, With<ScrollThumb>>,
    texts: TextPanes,
    nodes: NodePanes,
) {
    for (bar, children, mut node) in &mut bars {
        let Some((offset, content, view)) = metrics(bar.target, &texts, &nodes) else {
            continue;
        };
        let needed = content > view + 1.0 && view > 0.0;
        let display = if needed { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if !needed {
            continue;
        }
        let height = (view / content * 100.0).clamp(8.0, 100.0);
        let top = (offset / content * 100.0).clamp(0.0, 100.0 - height);
        for &child in children {
            if let Ok(mut thumb) = thumbs.get_mut(child) {
                thumb.height = percent(height);
                thumb.top = percent(top);
            }
        }
    }
}
