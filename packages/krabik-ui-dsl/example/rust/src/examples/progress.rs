//! Progress: a determinate bar driven by the app's state.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Button, ProgressIndicator, Row, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_TEXT, body, page};

// State

#[derive(Debug)]
pub struct ProgressState {
    value: f32,
}

impl Default for ProgressState {
    fn default() -> Self {
        Self { value: 0.4 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProgressMsg {
    Set(f32),
}

impl ProgressState {
    pub fn update(&mut self, msg: ProgressMsg) -> Command<ProgressMsg> {
        match msg {
            ProgressMsg::Set(value) => self.value = value,
        }
        Command::none()
    }
}

// View

pub fn view(state: &ProgressState) -> Widget<ProgressMsg> {
    page(
        "Progress",
        "A determinate bar driven by application state.",
        body![
            Text::new(format!("{:.0}%", state.value * 100.0))
                .size(20)
                .color(COLOR_TEXT),
            ProgressIndicator::new(state.value)
                .color(COLOR_ACCENT)
                .accessibility_label("Progress bar")
                .width_percent(1.0),
            Row::new()
                .spacing(8)
                .child(Button::new("Set 25%").on_click(ProgressMsg::Set(0.25)))
                .child(Button::new("Set 50%").on_click(ProgressMsg::Set(0.5)))
                .child(Button::new("Set 100%").on_click(ProgressMsg::Set(1.0))),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buttons_set_the_value() {
        let mut state = ProgressState::default();
        let _ = state.update(ProgressMsg::Set(1.0));
        assert_eq!(state.value, 1.0);
    }
}
