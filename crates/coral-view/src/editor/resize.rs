//! The handle on the panel's left edge: drag it to make the panel wider or thinner, double-click
//! it to go back to the usual width.

use bevy::picking::events::{PointerDrag, PointerDragEnd, PointerDragStart, PointerPress};
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

use super::Panel;
use crate::hud::CARDS_WIDTH;

const DEFAULT_WIDTH: f32 = 600.0;
/// The panel's title and its buttons still fit on one line.
const MIN_WIDTH: f32 = 420.0;
const HANDLE_WIDTH: f32 = 10.0;
/// A press that moves less than this is still a click.
const CLICK_SLOP: f32 = 4.0;
const GRIP: Color = Color::srgba(0.55, 0.7, 0.8, 0.35);
const GRIP_ACTIVE: Color = Color::srgb(0.45, 0.8, 0.9);

/// How wide the open panel is, in logical pixels.
#[derive(Resource)]
pub(super) struct PanelWidth {
    /// What the player asked for. Kept when the window gets too small for it, so the panel grows
    /// back with the window.
    wanted: f32,
    /// `wanted`, within what the window has room for.
    pub shown: f32,
    /// The width when the current drag started.
    dragged_from: Option<f32>,
    /// The last press moved the edge, so a quick press after it is not a double-click.
    moved: bool,
}

impl Default for PanelWidth {
    fn default() -> Self {
        Self {
            wanted: DEFAULT_WIDTH,
            shown: DEFAULT_WIDTH,
            dragged_from: None,
            moved: false,
        }
    }
}

impl PanelWidth {
    pub fn dragging(&self) -> bool {
        self.dragged_from.is_some()
    }
}

#[derive(Component)]
struct ResizeHandle;

#[derive(Component)]
struct Grip;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PanelWidth>()
        .add_systems(Update, (fit_panel.before(super::route_input), show_handle));
}

pub(super) fn spawn_handle(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                bottom: px(0),
                width: px(HANDLE_WIDTH),
                align_items: AlignItems::Center,
                ..default()
            },
            Hovered::default(),
            ResizeHandle,
        ))
        .with_child((
            Node {
                width: px(4),
                height: px(56),
                margin: UiRect::left(px(3)),
                border_radius: BorderRadius::all(px(2)),
                ..default()
            },
            BackgroundColor(GRIP),
            Grip,
        ))
        .observe(on_press)
        .observe(on_drag_start)
        .observe(on_drag)
        .observe(on_drag_end);
}

fn on_press(mut event: On<PointerPress>, mut width: ResMut<PanelWidth>) {
    event.propagate(false);
    if event.button != PointerButton::Primary {
        return;
    }
    if event.count >= 2 && !width.moved {
        width.wanted = DEFAULT_WIDTH;
    }
    width.moved = false;
}

fn on_drag_start(mut event: On<PointerDragStart>, mut width: ResMut<PanelWidth>) {
    event.propagate(false);
    if event.button == PointerButton::Primary {
        width.dragged_from = Some(width.shown);
    }
}

fn on_drag(mut event: On<PointerDrag>, mut width: ResMut<PanelWidth>) {
    event.propagate(false);
    if event.button == PointerButton::Primary
        && let Some(start) = width.dragged_from
    {
        width.wanted = start - event.distance.x;
    }
}

fn on_drag_end(mut event: On<PointerDragEnd>, mut width: ResMut<PanelWidth>) {
    event.propagate(false);
    if event.button == PointerButton::Primary {
        width.dragged_from = None;
        width.wanted = width.shown;
        width.moved = event.distance.x.abs() > CLICK_SLOP;
    }
}

/// The widest the panel gets in a view `view` wide: the players' cards keep their room beside it,
/// unless even the usual width leaves too little.
fn widest(view: f32) -> f32 {
    (view - CARDS_WIDTH).max(DEFAULT_WIDTH)
}

fn fit_panel(
    mut width: ResMut<PanelWidth>,
    cameras: Query<&Camera, With<IsDefaultUiCamera>>,
    mut panels: Query<&mut Node, With<Panel>>,
) {
    let view = cameras.iter().find_map(Camera::logical_target_size);
    let most = view.map_or(f32::INFINITY, |view| widest(view.x));
    let shown = width.wanted.clamp(MIN_WIDTH, most).round();
    if width.shown != shown {
        width.shown = shown;
    }
    for mut node in &mut panels {
        if node.width != px(shown) {
            node.width = px(shown);
        }
    }
}

/// Lights the grip up and shows the resize cursor while the handle is pointed at or dragged.
fn show_handle(
    mut commands: Commands,
    width: Res<PanelWidth>,
    handles: Query<&Hovered, With<ResizeHandle>>,
    mut grips: Query<&mut BackgroundColor, With<Grip>>,
    windows: Query<Entity, With<PrimaryWindow>>,
    mut was_active: Local<bool>,
) {
    let active = width.dragging() || handles.iter().any(|hovered| hovered.get());
    if *was_active == active {
        return;
    }
    *was_active = active;
    for mut grip in &mut grips {
        grip.0 = if active { GRIP_ACTIVE } else { GRIP };
    }
    for window in &windows {
        if active {
            commands
                .entity(window)
                .insert(CursorIcon::System(SystemCursorIcon::EwResize));
        } else {
            commands.entity(window).remove::<CursorIcon>();
        }
    }
}
