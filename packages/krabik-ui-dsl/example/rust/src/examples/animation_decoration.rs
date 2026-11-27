//! Decoration: fill, gradient, border, corners and elevation interpolate
//! with one transition.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{AnimationCurve, Button, Column, Gradient, Justify, Text, Widget};

use crate::common::{
    COLOR_AMBER, COLOR_BLUE, COLOR_COOL, COLOR_TEXT, COLOR_WARM, body, caption, page,
};

// State

/// Whether the card shows the warm palette.
#[derive(Debug)]
pub struct DecorationState {
    warm: bool,
}

impl Default for DecorationState {
    fn default() -> Self {
        Self { warm: true }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DecorationMsg {
    Toggle,
}

impl DecorationState {
    pub fn update(&mut self, msg: DecorationMsg) -> Command<DecorationMsg> {
        match msg {
            DecorationMsg::Toggle => self.warm = !self.warm,
        }
        Command::none()
    }
}

// View

pub fn view(state: &DecorationState) -> Widget<DecorationMsg> {
    let alt = state.warm;
    page(
        "Decoration",
        "Fill, gradient, border, corners and elevation interpolate with one transition.",
        body![
            Button::new(if alt { "Cool palette" } else { "Warm palette" })
                .on_click(DecorationMsg::Toggle),
            Column::new()
                .animate(360)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.8, 0.2, 1.0))
                .background(if alt { COLOR_WARM } else { COLOR_COOL })
                .border(
                    if alt { 1 } else { 3 },
                    if alt { COLOR_AMBER } else { COLOR_BLUE },
                )
                .corner_radius(if alt { 10 } else { 30 })
                .elevation(if alt { 2 } else { 12 })
                .padding(20)
                .spacing(8)
                .width_percent(1.0)
                .child(
                    Text::new(if alt { "Warm card" } else { "Cool card" })
                        .bold()
                        .color(COLOR_TEXT),
                )
                .child(caption(
                    "Background, border, corners and elevation animate together."
                )),
            Column::new()
                .animate(360)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.8, 0.2, 1.0))
                .gradient(if alt {
                    Gradient::vertical(0xFFF9_A825, 0xFFE6_5100)
                } else {
                    Gradient::horizontal(0xFF15_65C0, 0xFF6A_1B9A)
                })
                .corner_radius(if alt { 8 } else { 24 })
                .height(90)
                .width_percent(1.0)
                .padding(16)
                .justify_content(Justify::Center)
                .child(
                    Text::new(if alt {
                        "Warm gradient"
                    } else {
                        "Cool gradient"
                    })
                    .bold()
                    .color(0xFFFF_FFFF),
                ),
            caption("The gradient stops animate; changing orientation snaps."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_switches_the_target() {
        let mut state = DecorationState::default();
        assert!(state.warm);
        let _ = state.update(DecorationMsg::Toggle);
        assert!(!state.warm);
    }
}
