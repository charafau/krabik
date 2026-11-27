//! Radio buttons: independent controls; the app owns the mutual exclusion.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{RadioButton, Widget};

use crate::common::{body, caption, page};

const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

// State

#[derive(Debug)]
pub struct RadioButtonsState {
    choice: usize,
}

impl Default for RadioButtonsState {
    fn default() -> Self {
        Self { choice: 1 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RadioButtonsMsg {
    Choose(usize),
}

impl RadioButtonsState {
    pub fn update(&mut self, msg: RadioButtonsMsg) -> Command<RadioButtonsMsg> {
        match msg {
            RadioButtonsMsg::Choose(index) => self.choice = index.min(SIZES.len() - 1),
        }
        Command::none()
    }
}

// View

pub fn view(state: &RadioButtonsState) -> Widget<RadioButtonsMsg> {
    page(
        "Radio buttons",
        "These are independent controls: the application owns the mutual exclusion.",
        body![
            RadioButton::new("Small", state.choice == 0).on_toggle(|_| RadioButtonsMsg::Choose(0)),
            RadioButton::new("Medium", state.choice == 1).on_toggle(|_| RadioButtonsMsg::Choose(1)),
            RadioButton::new("Large", state.choice == 2).on_toggle(|_| RadioButtonsMsg::Choose(2)),
            caption(&format!("Selected: {}", SIZES[state.choice])),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_stays_in_range() {
        let mut state = RadioButtonsState::default();
        let _ = state.update(RadioButtonsMsg::Choose(2));
        assert_eq!(state.choice, 2);
        let _ = state.update(RadioButtonsMsg::Choose(9));
        assert_eq!(state.choice, 2);
    }
}
