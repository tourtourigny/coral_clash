//! Pasting into the editor's text boxes in the browser.
//!
//! Bevy pastes by asking the browser for the clipboard, which needs a permission that a player
//! may have refused or never been asked for. The browser's own paste event carries the text with
//! no permission, so on the web Ctrl+V (Cmd+V on a Mac) is kept away from Bevy and the text of
//! the paste event goes into the focused box instead. Natively Bevy's clipboard is used as is.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};

/// Text pasted since the last frame, waiting to go into the focused text box.
#[derive(Resource, Default)]
pub struct PastedText(pub Vec<String>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PastedText>()
        .add_systems(PreUpdate, insert_pasted_text);
    #[cfg(target_arch = "wasm32")]
    {
        web::listen();
        app.add_systems(First, web::collect);
    }
}

/// The text a box should receive: a one-line box gets the pasted lines joined by spaces and no
/// spaces around them, so a code copied with its line break still fits.
fn fit_to_box(text: &str, allow_newlines: bool) -> String {
    if allow_newlines {
        return text.replace("\r\n", "\n");
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn insert_pasted_text(
    mut pasted: ResMut<PastedText>,
    focus: Res<InputFocus>,
    mut boxes: Query<&mut EditableText>,
) {
    if pasted.0.is_empty() {
        return;
    }
    let texts = std::mem::take(&mut pasted.0);
    let Some(mut editable) = focus.get().and_then(|entity| boxes.get_mut(entity).ok()) else {
        return;
    };
    for text in texts {
        let text = fit_to_box(&text, editable.allow_newlines);
        if !text.is_empty() {
            editable.queue_edit(TextEdit::Insert(text.into()));
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::sync::Mutex;

    use bevy::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{AddEventListenerOptions, ClipboardEvent, KeyboardEvent};

    use super::PastedText;

    static PASTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub(super) fn listen() {
        let Some(window) = web_sys::window() else {
            return;
        };
        let keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(|event: KeyboardEvent| {
            let shortcut = (event.ctrl_key() || event.meta_key()) && !event.alt_key();
            if shortcut && event.key().eq_ignore_ascii_case("v") {
                event.stop_immediate_propagation();
            }
        });
        let options = AddEventListenerOptions::new();
        options.set_capture(true);
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
            "keydown",
            keydown.as_ref().unchecked_ref(),
            &options,
        );
        keydown.forget();

        let paste = Closure::<dyn FnMut(ClipboardEvent)>::new(|event: ClipboardEvent| {
            let text = event
                .clipboard_data()
                .and_then(|data| data.get_data("text/plain").ok());
            if let Some(text) = text.filter(|t| !t.is_empty()) {
                event.prevent_default();
                if let Ok(mut pasted) = PASTED.lock() {
                    pasted.push(text);
                }
            }
        });
        let _ = window.add_event_listener_with_callback("paste", paste.as_ref().unchecked_ref());
        paste.forget();
    }

    pub(super) fn collect(mut pasted: ResMut<PastedText>) {
        if let Ok(mut queue) = PASTED.lock() {
            pasted.0.append(&mut queue);
        }
    }
}
