//! The `text_field` widget: properties and builder.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::style::Color;
use crate::style::FontWeight;
use crate::widget::WidgetKind;
use crate::widgets::IntrinsicSize;
use crate::widgets::LeafWidget;
use crate::widgets::TextProps;

/// Which on-screen keyboard an input requests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardType {
    /// Free-form text.
    #[default]
    Text,
    /// An email address.
    Email,
    /// A number.
    Number,
    /// A phone number.
    Phone,
}

/// The action key shown on the keyboard of an input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImeAction {
    /// Let the platform choose the action.
    #[default]
    Default,
    /// Show a done key.
    Done,
    /// Show a next key.
    Next,
    /// Show a search key.
    Search,
    /// Show a send key.
    Send,
}

/// Platform-independent properties of a text input node.
#[derive(Clone, Debug, PartialEq, Widget)]
#[widget(
    name = TextField,
    text,
    about = "A native text input, for a line of text the user types: a name, a message, a password.\n\nOn Android it is `KrabikTextInput`, an `EditText`; on iOS a borderless `UITextField` inside a `UIView`. It is as large as its text, or as its placeholder while it is empty, on one line unless it is [`multiline`](Self::multiline). Give it a width, usually `.width_percent(1.0)`, so it does not shrink to a short text.\n\nThe text is the application's state: `on_change` reports every edit and the field shows whatever value the next view passes.\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Name(String), Save }\n# let name = String::new();\nlet field: Widget<Msg> = TextField::new(name)\n    .placeholder(\"Your name\")\n    .ime_action(ImeAction::Done)\n    .on_change(Msg::Name)\n    .on_submit(Msg::Save)\n    .width_percent(1.0)\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Name(String), Save }\n# let name = String::new();\nlet field: Widget<Msg> = view! {\n    TextField(\n        name,\n        placeholder: \"Your name\",\n        ime_action: ImeAction::Done,\n        on_change: Msg::Name,\n        on_submit: Msg::Save,\n        .fill_width,\n    )\n};\n```\n\n`multiline` is only applied on Android; on iOS the field stays one line.",
    new = "Creates an input showing the given text."
)]
pub struct TextFieldProps {
    /// The current text of the input.
    #[widget(arg)]
    pub value: String,
    /// The hint shown while the input is empty.
    #[widget(set)]
    pub placeholder: String,
    /// Reports the new text whenever it changes, for example
    /// `.on_change(Msg::NameChanged)`.
    pub on_change: Handler<String>,
    /// Sends `message` when the user presses the keyboard's action key.
    pub on_submit: Handler<()>,
    /// Reports `true` when the input gains focus and `false` when it loses it.
    pub on_focus: Handler<bool>,
    /// Whether the input accepts multiple lines of text. Android only: an iOS
    /// field stays one line.
    #[widget(set)]
    pub multiline: bool,
    /// Whether the text is obscured while typing, for a password. On Android
    /// it also replaces the [`keyboard`](Self::keyboard) with a text one.
    #[widget(set)]
    pub secure: bool,
    /// The keyboard layout the input requests.
    #[widget(set)]
    pub keyboard: KeyboardType,
    /// The action key shown on the keyboard.
    #[widget(set)]
    pub ime_action: ImeAction,
    /// Font size in logical points.
    #[widget(default = 16.0)]
    pub size: f32,
    /// Text color.
    #[widget(default = Color::TEXT)]
    pub color: Color,
    /// Font weight.
    #[widget(default = FontWeight::Normal)]
    pub weight: FontWeight,
    /// The text role the size and weight come from, and what was set by
    /// hand.
    #[widget(default = crate::typography::Typeset::role(crate::typography::TextRole::BodyLarge))]
    pub typeset: crate::typography::Typeset,
}

impl<M> TextField<M> {
    /// The current text of the input.
    pub fn value(&self) -> Option<&str> {
        match &self.0.kind {
            WidgetKind::Leaf(LeafWidget::TextField(props)) => Some(&props.value),
            _ => None,
        }
    }
}

impl IntrinsicSize for TextFieldProps {
    /// The size of the typed text. An empty input is measured from its hint,
    /// so the field keeps a stable size before the user types.
    fn intrinsic_size(&self, max_width: Option<f32>, measurer: &dyn Measure) -> Size {
        let content = if self.value.is_empty() {
            &self.placeholder
        } else {
            &self.value
        };
        let mut text = TextProps {
            content: content.clone(),
            size: self.size,
            color: self.color,
            weight: self.weight,
            ..TextProps::new("")
        };
        if !self.multiline {
            // A single-line input never grows taller when the text is longer
            // than the available width.
            text.max_lines = Some(1);
            text.ellipsis = true;
        }
        text.intrinsic_size(max_width, measurer)
    }
}
