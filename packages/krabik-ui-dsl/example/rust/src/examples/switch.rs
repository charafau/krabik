//! Switch: a boolean the app stores and the switch reflects.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Align, Row, Spacer, Switch, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_MUTED, COLOR_TEXT, body, page};

// State

#[derive(Debug, Default)]
pub struct SwitchState {
    notifications: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SwitchMsg {
    Notifications(bool),
}

impl SwitchState {
    pub fn update(&mut self, msg: SwitchMsg) -> Command<SwitchMsg> {
        match msg {
            SwitchMsg::Notifications(on) => self.notifications = on,
        }
        Command::none()
    }
}

// View

pub fn view(state: &SwitchState) -> Widget<SwitchMsg> {
    page(
        "Switch",
        "Booleans are simple: the app stores the state and the switch reflects it.",
        body![
            Row::new()
                .width_percent(1.0)
                .align_items(Align::Center)
                .child(Text::new("Notifications").size(18).color(COLOR_TEXT))
                .child(Spacer::new())
                .child(
                    Switch::new(state.notifications)
                        .on_toggle(SwitchMsg::Notifications)
                        .accessibility_label("Notifications"),
                ),
            if state.notifications {
                Text::new("Notifications are on.")
                    .size(16)
                    .color(COLOR_ACCENT)
            } else {
                Text::new("Notifications are off.")
                    .size(16)
                    .color(COLOR_MUTED)
            },
        ],
    )
}
