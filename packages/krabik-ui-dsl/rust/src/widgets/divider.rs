//! The `divider` widget: a thin line between pieces of content.

use std::marker::PhantomData;

use crate::style::{Color, IntoPoints, Length};
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};

/// A thin line that separates content: between the rows of a list, between
/// groups of settings.
///
/// It has no native view of its own: it is an empty node with a background
/// color, a `FrameLayout` on Android and a `UIView` on iOS.
///
/// It is one point thick in [`Color::OUTLINE`](crate::ui::Color::OUTLINE). In
/// a column it is horizontal and as wide as the column. In a row use
/// [`vertical`](Self::vertical), and call it before
/// [`thickness`](Self::thickness) and [`indent`](Self::indent): they look at
/// the direction the line has when they are called.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let list: Widget = Column::new()
///     .child(Text::new("Inbox"))
///     .child(Divider::new().indent(16))
///     .child(Text::new("Archive"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let list: Widget = view! {
///     Column {
///         Text("Inbox")
///         Divider(indent: 16)
///         Text("Archive")
///     }
/// };
/// ```
pub struct Divider<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Divider<M> {
    /// Creates a horizontal line, one point thick, in [`Color::OUTLINE`].
    pub fn new() -> Self {
        let mut element = RawWidget::leaf(WidgetKind::Column);
        element.style.height = Length::Points(1.0);
        element.style.background = Some(Color::OUTLINE);
        Self(element, PhantomData)
    }

    /// Makes the line vertical, for a row. The row stretches it to its
    /// height.
    pub fn vertical(mut self) -> Self {
        let thickness = match self.0.style.height {
            Length::Points(thickness) => thickness,
            _ => 1.0,
        };
        self.0.style.height = Length::Auto;
        self.0.style.width = Length::Points(thickness);
        self
    }

    /// Sets how thick the line is.
    pub fn thickness(mut self, value: impl IntoPoints) -> Self {
        let value = Length::Points(value.into_points());
        if matches!(self.0.style.width, Length::Points(_)) {
            self.0.style.width = value;
        } else {
            self.0.style.height = value;
        }
        self
    }

    /// Leaves this much room before the line starts.
    pub fn indent(mut self, value: impl IntoPoints) -> Self {
        let value = value.into_points();
        if matches!(self.0.style.width, Length::Points(_)) {
            self.0.style.margin.top = value;
        } else {
            self.0.style.margin.left = value;
        }
        self
    }

    /// Sets the color of the line.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.0.style.background = Some(color.into());
        self
    }
}

impl<M> Default for Divider<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Divider<M>> for Widget<M> {
    fn from(component: Divider<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(Divider);
