//! The `switch` widget: properties and builder.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::widgets::IntrinsicSize;

/// Platform-independent properties of a switch node.
#[derive(Clone, Debug, PartialEq, Eq, Widget)]
#[widget(
    name = Switch,
    about = "A native on/off switch, for a setting that takes effect at once.\n\nOn Android it is `KrabikSwitch`, a Material 3 `MaterialSwitch` that follows the app's theme; on iOS a `UISwitch`. It has no label: put a [`Text`](crate::ui::Text) beside it, and an `accessibility_label` on it. It keeps the native control's own size, measured from the platform, unless a width or height is set.\n\nThe state is the application's: `on_toggle` reports the new state and the switch shows whatever `Switch::new` is given.\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Notifications(bool) }\n# let notifications = true;\nlet row: Widget<Msg> = Row::new()\n    .align_items(Align::Center)\n    .child(Text::new(\"Notifications\"))\n    .child(Spacer::new())\n    .child(\n        Switch::new(notifications)\n            .on_toggle(Msg::Notifications)\n            .accessibility_label(\"Notifications\"),\n    )\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Notifications(bool) }\n# let notifications = true;\nlet row: Widget<Msg> = view! {\n    Row(align_items: Align::Center) {\n        Text(\"Notifications\")\n        Spacer\n        Switch(notifications, on_toggle: Msg::Notifications, accessibility_label: \"Notifications\")\n    }\n};\n```",
    new = "Creates a switch in the given state."
)]
pub struct SwitchProps {
    /// Whether the switch is on.
    #[widget(arg, set)]
    pub checked: bool,
    /// Reports the new state when the switch is toggled.
    pub on_toggle: Handler<bool>,
}

impl IntrinsicSize for SwitchProps {
    /// A switch keeps the native control's size; an explicit dimension in the
    /// style still overrides it.
    fn intrinsic_size(&self, max_width: Option<f32>, measurer: &dyn Measure) -> Size {
        let size = measurer.switch_size();
        Size::new(
            max_width.map_or(size.width, |width| width.min(size.width)),
            size.height,
        )
    }
}
