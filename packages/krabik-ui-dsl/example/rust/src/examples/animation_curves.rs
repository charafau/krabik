//! Curves & springs: four bars run the same width change with different
//! timing curves.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{AnimationCurve, Button, Color, Column, Spacer, Text, Widget};

use crate::common::{
    COLOR_ACCENT, COLOR_AMBER, COLOR_BLUE, COLOR_PURPLE, COLOR_TEXT, body, caption, page,
};

// State

/// Whether the bars aim for the wide width.
#[derive(Debug, Default)]
pub struct CurvesState {
    wide: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CurvesMsg {
    Run,
}

impl CurvesState {
    pub fn update(&mut self, msg: CurvesMsg) -> Command<CurvesMsg> {
        match msg {
            CurvesMsg::Run => self.wide = !self.wide,
        }
        Command::none()
    }
}

// View

pub fn view(state: &CurvesState) -> Widget<CurvesMsg> {
    let wide = state.wide;
    let bar = |label: &'static str, color: Color, curve: AnimationCurve| -> Widget<CurvesMsg> {
        Column::new()
            .spacing(6)
            .width_percent(1.0)
            .child(Text::new(label).color(COLOR_TEXT))
            .child(
                Spacer::new()
                    .width(if wide { 280 } else { 56 })
                    .height(22)
                    .background(color)
                    .corner_radius(11)
                    .animate(520)
                    .animation_curve(curve),
            )
            .into()
    };
    page(
        "Curves & springs",
        "Four bars run the same width change with different timing curves.",
        body![
            Button::new("Run curves").on_click(CurvesMsg::Run),
            Text::new(if wide {
                "Target: wide"
            } else {
                "Target: narrow"
            })
            .size(18)
            .color(COLOR_TEXT),
            bar("Linear", COLOR_BLUE, AnimationCurve::Linear),
            bar(
                "Cubic Bezier",
                COLOR_ACCENT,
                AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0),
            ),
            bar("Spring", COLOR_PURPLE, AnimationCurve::spring(0.55, 0.45)),
            bar("Ease out", COLOR_AMBER, AnimationCurve::EaseOut),
            caption("Run it again to compare how each curve settles."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_switches_the_target() {
        let mut state = CurvesState::default();
        assert!(!state.wide);
        let _ = state.update(CurvesMsg::Run);
        assert!(state.wide);
    }
}
