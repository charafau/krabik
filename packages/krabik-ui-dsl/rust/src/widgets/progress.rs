//! The `progress` widget: properties and builder.

use std::marker::PhantomData;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::MessageMap;
use crate::style::Color;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};
use crate::widgets::CONTROL_WIDTH;
use crate::widgets::IntrinsicSize;
use crate::widgets::LeafWidget;
use crate::widgets::WidgetProps;

/// Platform-independent properties of a progress indicator.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressProps {
    /// The progress in the range `0.0..=1.0`.
    pub value: f32,
    /// Color of the filled part.
    pub color: Color,
}

impl ProgressProps {
    /// Creates a progress indicator with the given fraction.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            color: Color::ACCENT,
        }
    }
}

/// Platform-independent properties of an indeterminate progress spinner.
#[derive(Clone, Debug, PartialEq)]
pub struct SpinnerProps {
    /// Color of the spinner.
    pub color: Color,
}

impl SpinnerProps {
    /// Creates a spinner with the default accent color.
    pub fn new() -> Self {
        Self {
            color: Color::ACCENT,
        }
    }
}

impl Default for SpinnerProps {
    fn default() -> Self {
        Self::new()
    }
}

/// A native progress indicator: a bar that shows how much of a task is done,
/// or a spinner while the amount is not known.
///
/// [`new`](Self::new) makes a bar. On Android it is a horizontal
/// `android.widget.ProgressBar`; on iOS a `UIProgressView`. It fills the width
/// it is given (200 points when nothing bounds it) and is 6 points tall.
///
/// [`indeterminate`](Self::indeterminate) makes a spinner. On Android it is a
/// circular `android.widget.ProgressBar`; on iOS a medium
/// `UIActivityIndicatorView`. It is a 24 point square.
///
/// Both are drawn in the accent color unless [`color`](Self::color) says
/// otherwise. Neither reports events.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # let downloaded = 0.4_f32;
/// let bar: Widget = ProgressIndicator::new(downloaded).into();
/// let spinner: Widget = ProgressIndicator::indeterminate().into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # let downloaded = 0.4_f32;
/// let bar: Widget = view! { ProgressIndicator(downloaded) };
/// let spinner: Widget = view! { ProgressIndicator::indeterminate() };
/// ```
pub struct ProgressIndicator<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> ProgressIndicator<M> {
    /// Creates a determinate progress indicator with a fraction in `0.0..=1.0`.
    pub fn new(value: f32) -> Self {
        Self(
            RawWidget::leaf(WidgetKind::Leaf(LeafWidget::Progress(ProgressProps::new(
                value.clamp(0.0, 1.0),
            )))),
            PhantomData,
        )
    }

    /// Creates an indeterminate progress spinner.
    pub fn indeterminate() -> Self {
        Self(
            RawWidget::leaf(WidgetKind::Leaf(LeafWidget::Spinner(SpinnerProps::new()))),
            PhantomData,
        )
    }

    /// Sets the color of the filled part or spinner.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        let color = color.into();
        match &mut self.0.kind {
            WidgetKind::Leaf(LeafWidget::Progress(props)) => props.color = color,
            WidgetKind::Leaf(LeafWidget::Spinner(props)) => props.color = color,
            _ => {}
        }
        self
    }
}

impl<M> From<ProgressIndicator<M>> for Widget<M> {
    fn from(component: ProgressIndicator<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(ProgressIndicator);

/// The intrinsic height of a progress bar.
const PROGRESS_HEIGHT: f32 = 6.0;
/// The side of an indeterminate spinner in logical points.
const SPINNER_SIZE: f32 = 24.0;

impl WidgetProps for ProgressProps {
    fn map_messages(&mut self, _wrap: &MessageMap) {}

    fn resolve_colors(&mut self, cx: &crate::style::ColorContext<'_>) {
        self.color = self.color.resolve_in(cx);
    }
}

impl IntrinsicSize for ProgressProps {
    /// A progress bar fills the width it is given.
    fn intrinsic_size(&self, max_width: Option<f32>, _measurer: &dyn Measure) -> Size {
        Size::new(max_width.unwrap_or(CONTROL_WIDTH), PROGRESS_HEIGHT)
    }
}

impl WidgetProps for SpinnerProps {
    fn map_messages(&mut self, _wrap: &MessageMap) {}

    fn resolve_colors(&mut self, cx: &crate::style::ColorContext<'_>) {
        self.color = self.color.resolve_in(cx);
    }
}

impl IntrinsicSize for SpinnerProps {
    /// A spinner is a fixed square.
    fn intrinsic_size(&self, _max_width: Option<f32>, _measurer: &dyn Measure) -> Size {
        Size::new(SPINNER_SIZE, SPINNER_SIZE)
    }
}
