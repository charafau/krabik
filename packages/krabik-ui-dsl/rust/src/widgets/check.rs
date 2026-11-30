//! The `check` widgets: properties and builder.

use std::marker::PhantomData;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::message::MessageMap;
use crate::style::Color;
use crate::style::FontWeight;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder, text_builder};
use crate::widgets::IntrinsicSize;
use crate::widgets::LeafWidget;
use crate::widgets::TextProps;
use crate::widgets::TextStyleMut;
use crate::widgets::WidgetProps;

/// Platform-independent properties of a checkbox or radio button.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckProps {
    /// The label shown next to the control.
    pub label: String,
    /// Whether the control is selected.
    pub checked: bool,
    /// Reported with the new state when the control is toggled.
    pub on_toggle: Handler<bool>,
    /// Font size of the label in logical points.
    pub size: f32,
    /// Color of the label.
    pub color: Color,
    /// Font weight of the label.
    pub weight: FontWeight,
    /// The text role the label's size and weight come from, if any, and
    /// what was set by hand.
    pub typeset: crate::typography::Typeset,
}

impl CheckProps {
    /// Creates a control with the given label and state.
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        Self {
            label: label.into(),
            checked,
            on_toggle: Handler::none(),
            size: 16.0,
            color: Color::TEXT,
            weight: FontWeight::Normal,
            typeset: Default::default(),
        }
    }
}

/// A native checkbox with a text label, for an option that is on or off
/// independently of the others.
///
/// On Android it is `KrabikCheckBox`, a `CheckBox`; on iOS a `UIButton`
/// showing the SF Symbols `square` and `checkmark.square.fill` before the
/// label. It is as wide as the 20 point box, a 28 point gap and the label,
/// and at least 48 points tall. The label is shown on one line; Android
/// ends it with an ellipsis when it does not fit.
///
/// The state is the application's: `on_toggle` reports the new state and
/// the box shows whatever `checked` says.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Wifi(bool) }
/// # let wifi = false;
/// let check: Widget<Msg> = Checkbox::new("Wi-Fi", wifi).on_toggle(Msg::Wifi).into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Wifi(bool) }
/// # let wifi = false;
/// let check: Widget<Msg> = view! { Checkbox("Wi-Fi", wifi, on_toggle: Msg::Wifi) };
/// ```
pub struct Checkbox<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Checkbox<M> {
    /// Creates a checkbox with the given label and state.
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        let label = label.into();
        let mut element = RawWidget::leaf(WidgetKind::Leaf(LeafWidget::Checkbox(CheckProps::new(
            label.clone(),
            checked,
        ))));
        element.style.accessibility_label = Some(label);
        Self(element, PhantomData)
    }

    /// Sets whether the checkbox is selected.
    pub fn checked(mut self, checked: bool) -> Self {
        if let WidgetKind::Leaf(LeafWidget::Checkbox(props)) = &mut self.0.kind {
            props.checked = checked;
        }
        self
    }

    /// Reports the new state when the control is toggled.
    pub fn on_toggle(mut self, message: impl Fn(bool) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Leaf(LeafWidget::Checkbox(props)) = &mut self.0.kind {
            props.on_toggle = Handler::new(message);
        }
        self
    }
}

impl<M> From<Checkbox<M>> for Widget<M> {
    fn from(component: Checkbox<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A native radio button with a text label, for one choice among a few
/// that are laid out by hand.
///
/// On Android it is `KrabikRadioButton`, a `RadioButton`; on iOS a
/// `UIButton` showing the SF Symbols `circle` and
/// `smallcircle.filled.circle` before the label. It sizes itself like a
/// [`Checkbox`]: indicator, gap and label, at least 48 points tall.
///
/// Radio buttons are independent controls; mutual exclusion is application
/// state, usually a selected index rendered as one checked button. When the
/// options are a plain list, [`RadioGroup`](crate::ui::RadioGroup) does
/// this for you.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Size(usize) }
/// # let choice = 0;
/// let sizes: Widget<Msg> = Column::new()
///     .child(RadioButton::new("Small", choice == 0).on_toggle(|_| Msg::Size(0)))
///     .child(RadioButton::new("Large", choice == 1).on_toggle(|_| Msg::Size(1)))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Size(usize) }
/// # let choice = 0;
/// let sizes: Widget<Msg> = view! {
///     Column {
///         RadioButton("Small", choice == 0, on_toggle: |_| Msg::Size(0))
///         RadioButton("Large", choice == 1, on_toggle: |_| Msg::Size(1))
///     }
/// };
/// ```
pub struct RadioButton<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> RadioButton<M> {
    /// Creates a radio button with the given label and state.
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        let label = label.into();
        let mut element = RawWidget::leaf(WidgetKind::Leaf(LeafWidget::RadioButton(
            CheckProps::new(label.clone(), checked),
        )));
        element.style.accessibility_label = Some(label);
        Self(element, PhantomData)
    }

    /// Sets whether the radio button is selected.
    pub fn checked(mut self, checked: bool) -> Self {
        if let WidgetKind::Leaf(LeafWidget::RadioButton(props)) = &mut self.0.kind {
            props.checked = checked;
        }
        self
    }

    /// Reports the new state when the control is toggled.
    pub fn on_toggle(mut self, message: impl Fn(bool) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Leaf(LeafWidget::RadioButton(props)) = &mut self.0.kind {
            props.on_toggle = Handler::new(message);
        }
        self
    }
}

impl<M> From<RadioButton<M>> for Widget<M> {
    fn from(component: RadioButton<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(Checkbox);
style_builder!(RadioButton);
text_builder!(Checkbox);
text_builder!(RadioButton);

/// The side of a checkbox or radio indicator in logical points.
pub(crate) const CHECK_INDICATOR: f32 = 20.0;
/// The space reserved between a check indicator and its label.
///
/// This covers the native button drawable and the control's internal text
/// inset, so the measured label always fits next to the indicator.
pub(crate) const CHECK_GAP: f32 = 28.0;
/// The minimum touch height of a checkbox or radio button.
pub(crate) const CHECK_HEIGHT: f32 = 48.0;

impl WidgetProps for CheckProps {
    fn map_messages(&mut self, wrap: &MessageMap) {
        self.on_toggle.map(wrap);
    }

    fn text_style(&mut self) -> Option<TextStyleMut<'_>> {
        Some(TextStyleMut {
            size: &mut self.size,
            color: &mut self.color,
            weight: &mut self.weight,
            typeset: &mut self.typeset,
        })
    }

    fn resolve_colors(&mut self, cx: &crate::style::ColorContext<'_>) {
        self.color = self.color.resolve_in(cx);
    }
}

impl IntrinsicSize for CheckProps {
    /// The indicator, the gap and the label, at least one touch target tall.
    fn intrinsic_size(&self, max_width: Option<f32>, measurer: &dyn Measure) -> Size {
        let inner_width = max_width.map(|width| (width - CHECK_INDICATOR - CHECK_GAP).max(0.0));
        let label = TextProps {
            content: self.label.clone(),
            size: self.size,
            color: self.color,
            weight: self.weight,
            ..TextProps::new("")
        };
        let text = label.intrinsic_size(inner_width, measurer);
        Size::new(
            text.width + CHECK_INDICATOR + CHECK_GAP,
            text.height.max(CHECK_HEIGHT),
        )
    }
}
