//! The `tab_bar` widget: properties and builder.

use std::marker::PhantomData;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::message::MessageMap;
use crate::style::Color;
use crate::style::FontWeight;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder, text_builder};
use crate::widgets::CONTROL_WIDTH;
use crate::widgets::Column;
use crate::widgets::IntrinsicSize;
use crate::widgets::LeafWidget;
use crate::widgets::TextStyleMut;
use crate::widgets::WidgetProps;

/// Platform-independent properties of a native tab bar.
#[derive(Clone, Debug, PartialEq)]
pub struct TabBarProps {
    /// The labels of the tabs, in display order.
    pub tabs: Vec<String>,
    /// The index of the selected tab.
    pub selected: usize,
    /// Reported with the index of the tab the user picked.
    pub on_select: Handler<usize>,
    /// Font size of the labels in logical points.
    pub size: f32,
    /// Color of the labels.
    pub color: Color,
    /// Font weight of the labels.
    pub weight: FontWeight,
    /// The text role the label's size and weight come from, if any, and
    /// what was set by hand.
    pub typeset: crate::typography::Typeset,
}

impl TabBarProps {
    /// Creates a tab bar with the given labels.
    pub fn new(tabs: Vec<String>) -> Self {
        Self {
            tabs,
            selected: 0,
            on_select: Handler::none(),
            size: 14.0,
            color: Color::TEXT,
            weight: FontWeight::Normal,
            typeset: Default::default(),
        }
    }
}

/// A native row of tabs that reports the tapped one. For switching between a
/// few views of the same content: day, week and month.
///
/// On Android it is a `KrabikTabBar`, a horizontal `LinearLayout` of equally
/// wide `TextView`s in which the selected tab is bold and the others faded.
/// On iOS it is a `UISegmentedControl`. It fills the width it is given (200
/// points when nothing bounds it) and is 48 points tall.
///
/// The application owns the selection: it stores the index it gets through
/// [`TabBar::on_select`] and passes it back with [`TabBar::selected`]. Use
/// [`Tabs`] to put the bar above content, and
/// [`TabsView`](crate::ui::TabsView) for pages that can also be swiped.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Period(usize) }
/// # let period = 0;
/// let bar: Widget<Msg> = TabBar::new(["Day", "Week", "Month"])
///     .selected(period)
///     .on_select(Msg::Period)
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Period(usize) }
/// # let period = 0;
/// let bar: Widget<Msg> = view! {
///     TabBar(["Day", "Week", "Month"], selected: period, on_select: Msg::Period)
/// };
/// ```
pub struct TabBar<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> TabBar<M> {
    /// Creates a tab bar with the given labels and the first tab selected.
    pub fn new(tabs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let tabs: Vec<String> = tabs.into_iter().map(Into::into).collect();
        Self(
            RawWidget::leaf(WidgetKind::Leaf(LeafWidget::TabBar(TabBarProps::new(tabs)))),
            PhantomData,
        )
    }

    /// Sets the index of the selected tab.
    pub fn selected(mut self, index: usize) -> Self {
        if let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut self.0.kind {
            props.selected = index;
        }
        self
    }

    /// Reports the index of the tab the user picked.
    pub fn on_select(mut self, message: impl Fn(usize) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut self.0.kind {
            props.on_select = Handler::new(message);
        }
        self
    }
}

impl<M> From<TabBar<M>> for Widget<M> {
    fn from(component: TabBar<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A [`TabBar`] stacked above application-owned content.
///
/// It is a [`Column`](crate::ui::Column) of a [`TabBar`] and the children
/// given with [`Tabs::child`]; it has no native tab controller. The
/// application chooses which content to build for the current index and
/// updates it from [`Tabs::on_select`]. Its size is the column's: as wide as
/// its parent allows and as tall as the bar and the content.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Tab(usize) }
/// # let tab = 1;
/// let content = ["Overview", "Details", "Settings"][tab];
/// let tabs: Widget<Msg> = Tabs::new(["Overview", "Details", "Settings"])
///     .selected(tab)
///     .on_select(Msg::Tab)
///     .child(Text::new(content).padding(16))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Tab(usize) }
/// # let tab = 1;
/// let content = ["Overview", "Details", "Settings"][tab];
/// let tabs: Widget<Msg> = view! {
///     Tabs(["Overview", "Details", "Settings"], selected: tab, on_select: Msg::Tab) {
///         Text(content, padding: 16)
///     }
/// };
/// ```
pub struct Tabs<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Tabs<M> {
    /// Creates a tab bar with the given labels above empty content.
    pub fn new(tabs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut column = Column::<M>::new();
        column.0.children.push(TabBar::<M>::new(tabs).0);
        Self(column.0, PhantomData)
    }

    /// Sets the index of the selected tab.
    pub fn selected(mut self, index: usize) -> Self {
        if let Some(tab_bar) = self.0.children.first_mut()
            && let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut tab_bar.kind
        {
            props.selected = index;
        }
        self
    }

    /// Reports the index of the tab the user picked.
    pub fn on_select(mut self, message: impl Fn(usize) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        if let Some(tab_bar) = self.0.children.first_mut()
            && let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut tab_bar.kind
        {
            props.on_select = Handler::new(message);
        }
        self
    }

    /// Appends the content shown below the tab bar.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> From<Tabs<M>> for Widget<M> {
    fn from(component: Tabs<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(TabBar);
text_builder!(TabBar);

/// The height of a native tab bar.
const TAB_BAR_HEIGHT: f32 = 48.0;

impl WidgetProps for TabBarProps {
    fn map_messages(&mut self, wrap: &MessageMap) {
        self.on_select.map(wrap);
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

impl IntrinsicSize for TabBarProps {
    /// A tab bar fills the available width and has a fixed touch height.
    fn intrinsic_size(&self, max_width: Option<f32>, _measurer: &dyn Measure) -> Size {
        Size::new(max_width.unwrap_or(CONTROL_WIDTH), TAB_BAR_HEIGHT)
    }
}
