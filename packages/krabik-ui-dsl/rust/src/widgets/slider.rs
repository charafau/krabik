//! The `slider` widget: properties and builder.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::style::Color;
use crate::widgets::CONTROL_WIDTH;
use crate::widgets::IntrinsicSize;

/// Platform-independent properties of a slider.
#[derive(Clone, Debug, PartialEq, Widget)]
#[widget(
    name = Slider,
    about = "A native slider, for a value in a range where the exact number matters less than its place, such as a volume.\n\nOn Android it is `KrabikSeekBar`, a `SeekBar`; on iOS a `UISlider`. It fills the width it is given (200 points when nothing limits it) and is 40 points tall.\n\nThe value is the application's state. The reported value is snapped to the range and to `step` before it reaches `on_change`.\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Volume(f32) }\n# let volume = 40.0;\nlet slider: Widget<Msg> = Slider::new(volume)\n    .min(0.0)\n    .max(100.0)\n    .step(10.0)\n    .on_change(Msg::Volume)\n    .width_percent(1.0)\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Volume(f32) }\n# let volume = 40.0;\nlet slider: Widget<Msg> = view! {\n    Slider(volume, min: 0.0, max: 100.0, step: 10.0, on_change: Msg::Volume, .fill_width)\n};\n```\n\n`min`, `max` and `step` take an `f32`, so write `100.0`, not `100`.",
    new = "Creates a slider with the given value and the default range `0..=1`."
)]
pub struct SliderProps {
    /// The current value.
    #[widget(arg)]
    pub value: f32,
    /// The lowest selectable value.
    #[widget(default = 0.0, set)]
    pub min: f32,
    /// The highest selectable value.
    #[widget(default = 1.0, set)]
    pub max: f32,
    /// The interval values snap to. A non-positive step, or `None`, means a
    /// continuous slider.
    #[widget(set(with = positive_step, from = f32))]
    pub step: Option<f32>,
    /// Reports the new value whenever it changes.
    pub on_change: Handler<f32>,
    /// Color of the active track and thumb. iOS tints the active track only.
    #[widget(default = Color::ACCENT, set(into))]
    pub color: Color,
}

fn positive_step(step: f32) -> Option<f32> {
    (step > 0.0).then_some(step)
}

/// Snaps a slider value to its range and step.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn snap_slider_value(value: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    let low = min.min(max);
    let high = max.max(min);
    let clamped = value.clamp(low, high);
    match step {
        Some(step) if step > 0.0 => {
            let snapped = low + ((clamped - low) / step).round() * step;
            snapped.clamp(low, high)
        }
        _ => clamped,
    }
}

/// The intrinsic height of a slider.
const SLIDER_HEIGHT: f32 = 40.0;

impl IntrinsicSize for SliderProps {
    /// A slider fills the width it is given and has a fixed touch height.
    fn intrinsic_size(&self, max_width: Option<f32>, _measurer: &dyn Measure) -> Size {
        Size::new(max_width.unwrap_or(CONTROL_WIDTH), SLIDER_HEIGHT)
    }
}
