//! The `button` widget: properties and builder.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::style::Color;
use crate::style::{Font, FontWeight};
use crate::typography::TextRole;
use crate::widgets::IntrinsicSize;
use crate::widgets::TextProps;

/// Platform-independent properties of a button node.
#[derive(Clone, Debug, PartialEq, Widget)]
#[widget(
    name = Button,
    text,
    about = "A native button with a text label, for an action the user starts.\n\nOn Android it is an `android.widget.Button` with the stock capitals, minimum size and insets removed; on iOS a system `UIButton`. It is as large as its label plus 16 points on each side and 12 above and below, so a button with the default font is 44 points tall.\n\n[`Button::new`] is a plain button. [`Button::filled`] and [`Button::outlined`] add a look made of the usual style methods, which can be replaced one by one.\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Save, Cancel }\nlet buttons: Widget<Msg> = Row::new()\n    .spacing(8)\n    .child(Button::outlined(\"Cancel\").on_click(Msg::Cancel))\n    .child(Button::filled(\"Save\").on_click(Msg::Save))\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Save, Cancel }\nlet buttons: Widget<Msg> = view! {\n    Row(spacing: 8) {\n        Button::outlined(\"Cancel\", on_click: Msg::Cancel)\n        Button::filled(\"Save\", on_click: Msg::Save)\n    }\n};\n```",
    new = "Creates a button with the given label."
)]
pub struct ButtonProps {
    /// The label shown on the button.
    #[widget(arg)]
    pub label: String,
    /// Sends `message` when the button is pressed.
    pub on_click: Handler<()>,
    /// Font size in logical points.
    #[widget(default = 16.0)]
    pub size: f32,
    /// Text color.
    #[widget(default = Color::TEXT)]
    pub color: Color,
    /// Font weight.
    #[widget(default = FontWeight::Normal)]
    pub weight: FontWeight,
    /// The text role the label's size and weight come from, if any, and
    /// what was set by hand.
    #[widget(default = crate::typography::Typeset::default())]
    pub typeset: crate::typography::Typeset,
    /// The font of the label; the system's unless a file is named.
    #[widget(set)]
    pub font: Font,
}

/// The horizontal padding a button adds around its label.
const BUTTON_PADDING_X: f32 = 16.0;
/// The vertical padding a button adds around its label.
const BUTTON_PADDING_Y: f32 = 12.0;
/// The smallest height a button label is given.
const BUTTON_MIN_HEIGHT: f32 = 20.0;

impl IntrinsicSize for ButtonProps {
    /// The label plus the button's own padding.
    fn intrinsic_size(&self, max_width: Option<f32>, measurer: &dyn Measure) -> Size {
        let inner_width = max_width.map(|width| (width - BUTTON_PADDING_X * 2.0).max(0.0));
        let label = TextProps {
            content: self.label.clone(),
            size: self.size,
            color: self.color,
            weight: self.weight,
            font: self.font.clone(),
            ..TextProps::new("")
        };
        let text = label.intrinsic_size(inner_width, measurer);
        Size::new(
            text.width + BUTTON_PADDING_X * 2.0,
            text.height.max(BUTTON_MIN_HEIGHT) + BUTTON_PADDING_Y * 2.0,
        )
    }
}

impl<M> Button<M> {
    /// Creates a button that stands out: [`Color::ON_PRIMARY`] text on
    /// [`Color::PRIMARY`], the theme's accent, with rounded ends. The label
    /// is in the theme's [`TextRole::LabelLarge`]. For the one main action of a screen.
    ///
    /// It is a [`Button::new`] with a look, so every style method still
    /// applies and replaces what it sets.
    pub fn filled(label: impl Into<String>) -> Self {
        Self::new(label)
            .style(TextRole::LabelLarge)
            .color(Color::ON_PRIMARY)
            .background(Color::ACCENT)
            .corner_radius(22)
    }

    /// Creates a button with an outline: text in the theme's accent in a
    /// rounded border.
    /// For an action next to a filled one.
    pub fn outlined(label: impl Into<String>) -> Self {
        Self::new(label)
            .style(TextRole::LabelLarge)
            .color(Color::ACCENT)
            .border(1, Color::OUTLINE)
            .corner_radius(22)
    }
}
