//! Frames & opacity: frame size, position and opacity follow state changes
//! with a spring curve; a text enters and exits with a fade and scale.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{AnimationCurve, Button, Column, Spacer, Text, Widget};

use crate::common::{
    COLOR_ACCENT, COLOR_BORDER, COLOR_DONE, COLOR_MUTED, COLOR_SURFACE, COLOR_TEXT, body, page,
};

// State

/// Whether the panel is open.
#[derive(Debug)]
pub struct AnimationsState {
    open: bool,
}

impl Default for AnimationsState {
    fn default() -> Self {
        Self { open: true }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimationsMsg {
    Toggle,
}

impl AnimationsState {
    pub fn update(&mut self, msg: AnimationsMsg) -> Command<AnimationsMsg> {
        match msg {
            AnimationsMsg::Toggle => self.open = !self.open,
        }
        Command::none()
    }
}

// View

pub fn view(state: &AnimationsState) -> Widget<AnimationsMsg> {
    let open = state.open;
    let extra: Widget<AnimationsMsg> = if open {
        Text::new("Entered with a fade and scale.")
            .color(COLOR_ACCENT)
            .animate_enter(220)
            .enter_curve(AnimationCurve::spring(0.7, 0.3))
            .animate_exit(160)
            .exit_curve(AnimationCurve::EaseIn)
            .into()
    } else {
        Spacer::new().height(0).into()
    };
    page(
        "Frames & opacity",
        "Frame size, position and opacity follow state changes with a spring curve.",
        body![
            Button::new(if open { "Hide panel" } else { "Show panel" })
                .on_click(AnimationsMsg::Toggle),
            Column::new()
                .animate(320)
                .animation_curve(AnimationCurve::spring(0.72, 0.35))
                .background(if open { COLOR_DONE } else { COLOR_SURFACE })
                .border(
                    if open { 2 } else { 1 },
                    if open { COLOR_ACCENT } else { COLOR_BORDER }
                )
                .corner_radius(if open { 18 } else { 8 })
                .padding(16)
                .spacing(8)
                .width_percent(1.0)
                .child(
                    Text::new(if open {
                        "Panel is open."
                    } else {
                        "Panel is closed."
                    })
                    .bold()
                    .color(COLOR_TEXT),
                )
                .child(extra),
            Text::new("This caption follows a custom cubic Bezier curve.")
                .color(COLOR_MUTED)
                .animate(320)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0)),
            Text::new("Opacity and decoration share the panel's spring.")
                .size(18)
                .color(COLOR_ACCENT)
                .opacity(if open { 1.0 } else { 0.25 })
                .animate(320)
                .animation_curve(AnimationCurve::spring(0.72, 0.35)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_opens_and_closes_the_panel() {
        let mut state = AnimationsState::default();
        assert!(state.open);
        let _ = state.update(AnimationsMsg::Toggle);
        assert!(!state.open);
    }
}
