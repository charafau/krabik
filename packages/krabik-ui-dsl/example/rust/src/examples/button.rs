//! Button: clicks send typed messages; a disabled button ignores input.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Button, Font, Text, Widget};

use crate::common::{COLOR_TEXT, FONT_SCRIPT, body, page};

// State

/// How often the buttons were pressed.
#[derive(Debug, Default)]
pub struct ButtonState {
    taps: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ButtonMsg {
    Tap,
    Reset,
}

impl ButtonState {
    pub fn update(&mut self, msg: ButtonMsg) -> Command<ButtonMsg> {
        match msg {
            ButtonMsg::Tap => self.taps += 1,
            ButtonMsg::Reset => self.taps = 0,
        }
        Command::none()
    }
}

// View

pub fn view(state: &ButtonState) -> Widget<ButtonMsg> {
    page(
        "Button",
        "Clicks dispatch typed events; disabled buttons ignore input.",
        body![
            Text::new(format!("Taps: {}", state.taps))
                .size(20)
                .color(COLOR_TEXT),
            Button::new("Add one").on_click(ButtonMsg::Tap),
            Button::new("Reset").on_click(ButtonMsg::Reset),
            Button::new("Disabled").enabled(false),
            Button::new("In a font from a file")
                .font(Font::asset(FONT_SCRIPT))
                .on_click(ButtonMsg::Tap),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps_count_and_reset() {
        let mut state = ButtonState::default();
        let _ = state.update(ButtonMsg::Tap);
        let _ = state.update(ButtonMsg::Tap);
        assert_eq!(state.taps, 2);
        let _ = state.update(ButtonMsg::Reset);
        assert_eq!(state.taps, 0);
    }
}
