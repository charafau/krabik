//! view! basics: a small settings card written with the `view!` macro
//! instead of builder chains. Every other page of the showcase uses
//! builders, so the two styles can be compared side by side.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Button, Checkbox, Column, Row, Slider, Spacer, Switch, Text, Widget,
};
use krabik_ui_dsl::view;

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, COLOR_TEXT, caption, heading, page};

/// The topics a reader can follow, in the order they are shown.
const TOPICS: [&str; 4] = ["Rust", "Mobile", "Design", "Testing"];

// State

#[derive(Debug)]
pub struct MacroBasicsState {
    notifications: bool,
    volume: f32,
    /// One flag per entry of `TOPICS`.
    following: [bool; 4],
}

impl Default for MacroBasicsState {
    fn default() -> Self {
        Self {
            notifications: true,
            volume: 40.0,
            following: [true, false, true, false],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MacroBasicsMsg {
    Notifications(bool),
    Volume(f32),
    Follow(usize, bool),
    Reset,
}

impl MacroBasicsState {
    pub fn update(&mut self, msg: MacroBasicsMsg) -> Command<MacroBasicsMsg> {
        match msg {
            MacroBasicsMsg::Notifications(on) => self.notifications = on,
            MacroBasicsMsg::Volume(value) => self.volume = value.round(),
            MacroBasicsMsg::Follow(index, on) => {
                if let Some(flag) = self.following.get_mut(index) {
                    *flag = on;
                }
            }
            MacroBasicsMsg::Reset => *self = Self::default(),
        }
        Command::none()
    }
}

// View

pub fn view(state: &MacroBasicsState) -> Widget<MacroBasicsMsg> {
    page(
        "view! basics",
        "This page is written with the view! macro. Each line becomes the builder calls the \
         other pages write by hand.",
        vec![settings_card(state), topics_card(state), footer()],
    )
}

/// `Name(arguments, name: value, .flag) { children }`, and `if` among the
/// children.
fn settings_card(state: &MacroBasicsState) -> Widget<MacroBasicsMsg> {
    view! {
        Column(.fill_width, padding: 16, spacing: 12, background: COLOR_SURFACE, corner_radius: 12) {
            heading("Settings")
            Row(.fill_width, align_items: Align::Center) {
                Text("Notifications", size: 16, color: COLOR_TEXT)
                Spacer
                Switch(
                    state.notifications,
                    on_toggle: MacroBasicsMsg::Notifications,
                    accessibility_label: "Notifications",
                )
            }
            if state.notifications {
                Row(.fill_width, spacing: 8, align_items: Align::Center) {
                    Text(format!("Volume: {:.0}", state.volume), size: 14, color: COLOR_TEXT)
                    Slider(
                        state.volume,
                        min: 0.0,
                        max: 100.0,
                        on_change: MacroBasicsMsg::Volume,
                        grow: 1.0,
                        accessibility_label: "Volume",
                    )
                }
            } else {
                caption("Notifications are off, so there is no volume to set.")
            }
        }
    }
}

/// `let` and `for` inside a block.
fn topics_card(state: &MacroBasicsState) -> Widget<MacroBasicsMsg> {
    view! {
        Column(.fill_width, padding: 16, spacing: 8, background: COLOR_SURFACE, corner_radius: 12) {
            let count = state.following.iter().filter(|on| **on).count();
            heading("Topics")
            caption(&format!("Following {count} of {}.", TOPICS.len()))
            for (index, topic) in TOPICS.iter().enumerate() {
                Checkbox(
                    *topic,
                    state.following[index],
                    on_toggle: move |on| MacroBasicsMsg::Follow(index, on),
                    accessibility_label: *topic,
                )
            }
            if count == 0 {
                Text("Pick at least one topic.", size: 14, color: COLOR_ACCENT)
            }
        }
    }
}

/// Another constructor (`Button::outlined`) and a dotted flag.
fn footer() -> Widget<MacroBasicsMsg> {
    view! {
        Row(.fill_width) {
            Spacer
            Button::outlined("Reset", on_click: MacroBasicsMsg::Reset)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_shows_only_with_notifications_on() {
        let mut state = MacroBasicsState::default();
        assert!(format!("{:?}", view(&state)).contains("Volume: 40"));
        let _ = state.update(MacroBasicsMsg::Notifications(false));
        let text = format!("{:?}", view(&state));
        assert!(!text.contains("Volume: 40"));
        assert!(text.contains("there is no volume to set"));
    }

    #[test]
    fn following_counts_the_checked_topics() {
        let mut state = MacroBasicsState::default();
        assert!(format!("{:?}", view(&state)).contains("Following 2 of 4."));
        let _ = state.update(MacroBasicsMsg::Follow(0, false));
        let _ = state.update(MacroBasicsMsg::Follow(2, false));
        let text = format!("{:?}", view(&state));
        assert!(text.contains("Following 0 of 4.") && text.contains("Pick at least one topic."));
        let _ = state.update(MacroBasicsMsg::Reset);
        assert_eq!(state.following, [true, false, true, false]);
    }
}
