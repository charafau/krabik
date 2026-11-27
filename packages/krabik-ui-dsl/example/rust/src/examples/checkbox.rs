//! Checkbox: independent checkboxes, each with its own toggle message.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Checkbox, Widget};

use crate::common::{body, caption, page};

// State

#[derive(Debug)]
pub struct CheckboxState {
    wifi: bool,
    bluetooth: bool,
}

impl Default for CheckboxState {
    fn default() -> Self {
        Self {
            wifi: true,
            bluetooth: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckboxMsg {
    Wifi(bool),
    Bluetooth(bool),
}

impl CheckboxState {
    pub fn update(&mut self, msg: CheckboxMsg) -> Command<CheckboxMsg> {
        match msg {
            CheckboxMsg::Wifi(on) => self.wifi = on,
            CheckboxMsg::Bluetooth(on) => self.bluetooth = on,
        }
        Command::none()
    }
}

// View

pub fn view(state: &CheckboxState) -> Widget<CheckboxMsg> {
    page(
        "Checkbox",
        "Independent checkboxes, each with its own toggle action.",
        body![
            Checkbox::new("Wi-Fi", state.wifi)
                .on_toggle(CheckboxMsg::Wifi)
                .accessibility_label("Wi-Fi"),
            caption(if state.wifi {
                "Wi-Fi is on."
            } else {
                "Wi-Fi is off."
            }),
            Checkbox::new("Bluetooth", state.bluetooth)
                .on_toggle(CheckboxMsg::Bluetooth)
                .accessibility_label("Bluetooth"),
            caption(if state.bluetooth {
                "Bluetooth is on."
            } else {
                "Bluetooth is off."
            }),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_checkbox_has_its_own_value() {
        let mut state = CheckboxState::default();
        let _ = state.update(CheckboxMsg::Wifi(false));
        let _ = state.update(CheckboxMsg::Bluetooth(true));
        assert!(!state.wifi);
        assert!(state.bluetooth);
    }
}
