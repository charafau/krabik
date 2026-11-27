//! Radio group: the group owns the selection and reports the chosen index
//! with one message.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{RadioGroup, Widget};

use crate::common::{body, caption, page};

const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

// State

#[derive(Debug)]
pub struct RadioGroupState {
    size: usize,
}

impl Default for RadioGroupState {
    fn default() -> Self {
        Self { size: 1 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RadioGroupMsg {
    Size(usize),
}

impl RadioGroupState {
    pub fn update(&mut self, msg: RadioGroupMsg) -> Command<RadioGroupMsg> {
        match msg {
            RadioGroupMsg::Size(index) => self.size = index.min(SIZES.len() - 1),
        }
        Command::none()
    }
}

// View

pub fn view(state: &RadioGroupState) -> Widget<RadioGroupMsg> {
    page(
        "Radio group",
        "The group owns the selection and reports the chosen index with one event.",
        body![
            RadioGroup::new(SIZES)
                .selected(state.size)
                .on_select(RadioGroupMsg::Size)
                .accessibility_label("Size")
                .width_percent(1.0),
            caption(&format!("Selected: {}", SIZES[state.size])),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_medium_and_follows_the_group() {
        let mut state = RadioGroupState::default();
        assert_eq!(state.size, 1);
        let _ = state.update(RadioGroupMsg::Size(2));
        assert_eq!(state.size, 2);
        let _ = state.update(RadioGroupMsg::Size(7));
        assert_eq!(state.size, 2);
    }
}
