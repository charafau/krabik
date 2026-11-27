//! Slider: continuous sliders report every change; stepped sliders quantize
//! the value.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Slider, Text, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

// State

#[derive(Debug)]
pub struct SliderState {
    volume: f32,
    stepped: f32,
}

impl Default for SliderState {
    fn default() -> Self {
        Self {
            volume: 40.0,
            stepped: 30.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SliderMsg {
    Volume(f32),
    Stepped(f32),
}

impl SliderState {
    pub fn update(&mut self, msg: SliderMsg) -> Command<SliderMsg> {
        match msg {
            SliderMsg::Volume(value) => self.volume = value,
            SliderMsg::Stepped(value) => self.stepped = value,
        }
        Command::none()
    }
}

// View

pub fn view(state: &SliderState) -> Widget<SliderMsg> {
    page(
        "Slider",
        "Continuous sliders report every change; stepped sliders quantize the value.",
        body![
            Text::new(format!("Volume: {:.0}", state.volume))
                .size(18)
                .color(COLOR_TEXT),
            Slider::new(state.volume)
                .min(0.0)
                .max(100.0)
                .on_change(SliderMsg::Volume)
                .accessibility_label("Volume")
                .width_percent(1.0),
            Text::new(format!("Stepped: {:.0}", state.stepped))
                .size(18)
                .color(COLOR_TEXT),
            Slider::new(state.stepped)
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .on_change(SliderMsg::Stepped)
                .accessibility_label("Stepped volume")
                .width_percent(1.0),
            caption("The stepped slider only reports multiples of ten."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepped_slider_keeps_the_snapped_value_from_the_dsl() {
        let mut state = SliderState::default();
        assert_eq!(state.volume, 40.0);
        let _ = state.update(SliderMsg::Stepped(70.0));
        assert_eq!(state.stepped, 70.0);
    }
}
