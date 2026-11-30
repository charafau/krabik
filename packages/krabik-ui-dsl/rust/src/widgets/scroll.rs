//! The `scroll` widget: properties and builder.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};

/// The axis a scroll container scrolls along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    /// Scroll vertically.
    #[default]
    Vertical,
    /// Scroll horizontally.
    Horizontal,
}

/// Pull-to-refresh on a vertical scroll container or a list.
///
/// The gesture and its indicator are the platform's own. The application
/// decides how long the indicator stays: it is shown while `refreshing` is
/// true, so an application that sets it when the refresh starts and clears
/// it when the data arrives gets the usual behaviour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Refresh {
    /// Sends its message when the user pulls down past the top.
    pub on_refresh: Handler<()>,
    /// Whether the refresh indicator is showing.
    pub refreshing: bool,
}

impl Refresh {
    /// Whether the container offers the gesture at all.
    pub fn is_enabled(&self) -> bool {
        self.on_refresh.is_set()
    }
}

/// Platform-independent properties of a scroll container.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollProps {
    /// The axis the container scrolls along.
    pub axis: Axis,
    /// Pull-to-refresh, for a vertical container.
    pub refresh: Refresh,
}

/// A native scroll container, for content that may be larger than the
/// space it is given: a long form, a settings page, a strip of chips.
///
/// On Android it is a `ScrollView`, or a `HorizontalScrollView` for
/// [`horizontal`](Self::horizontal), with a fading edge where the content
/// continues; with [`on_refresh`](Self::on_refresh) it sits in a
/// `SwipeRefreshLayout`. On iOS it is a `UIScrollView` that bounces along
/// its axis, with a `UIRefreshControl` for pull-to-refresh. Both clip their
/// content.
///
/// Its children are laid out like those of a [`Column`](crate::ui::Column),
/// or of a [`Row`](crate::ui::Row) when it is horizontal, and keep their
/// whole length along the scroll axis; across it they stretch to the scroll
/// view unless `align_items` says otherwise. Without a size the scroll view
/// is as large as its content and nothing scrolls, so give it a bounded
/// size: `.grow(1)` in a column, a fixed height, or a percentage of a parent
/// whose size is known. For many similar rows a [`List`](crate::ui::List)
/// is cheaper: it only builds the rows that are on screen.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let mut rows = Column::new().spacing(8);
/// for index in 1..=20 {
///     rows = rows.child(Text::new(format!("Row {index}")));
/// }
/// let scroll: Widget = ScrollView::new()
///     .width_percent(1.0)
///     .height(220)
///     .child(rows)
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let scroll: Widget = view! {
///     ScrollView(.fill_width, height: 220) {
///         Column(spacing: 8) {
///             for index in 1..=20 {
///                 Text(format!("Row {index}"))
///             }
///         }
///     }
/// };
/// ```
pub struct ScrollView<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> ScrollView<M> {
    /// Creates a vertical scroll container.
    pub fn new() -> Self {
        Self(
            RawWidget::container(WidgetKind::Scroll(ScrollProps {
                axis: Axis::Vertical,
                refresh: Refresh::default(),
            })),
            PhantomData,
        )
    }

    /// Creates a horizontal scroll container.
    pub fn horizontal() -> Self {
        Self(
            RawWidget::container(WidgetKind::Scroll(ScrollProps {
                axis: Axis::Horizontal,
                refresh: Refresh::default(),
            })),
            PhantomData,
        )
    }

    /// The axis the container scrolls along.
    pub fn axis(&self) -> Axis {
        match &self.0.kind {
            WidgetKind::Scroll(props) => props.axis,
            _ => Axis::Vertical,
        }
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }

    /// Sends `message` when the user pulls the content down past its top:
    /// the platform's pull-to-refresh. A horizontal container ignores it.
    ///
    /// Show the indicator for as long as the refresh takes with
    /// [`refreshing`](Self::refreshing).
    pub fn on_refresh(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        if let WidgetKind::Scroll(props) = &mut self.0.kind
            && props.axis == Axis::Vertical
        {
            props.refresh.on_refresh = Handler::new(move |()| message.clone());
        }
        self
    }

    /// Shows the refresh indicator while `refreshing` is true.
    pub fn refreshing(mut self, refreshing: bool) -> Self {
        if let WidgetKind::Scroll(props) = &mut self.0.kind {
            props.refresh.refreshing = refreshing;
        }
        self
    }
}

impl<M> Default for ScrollView<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<ScrollView<M>> for Widget<M> {
    fn from(component: ScrollView<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(ScrollView);
