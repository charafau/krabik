//! The `pager` widget: properties and builder.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::style::Length;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};
use crate::widgets::LeafWidget;
use crate::widgets::{Column, TabBar};
use std::sync::Arc;

/// Platform-independent properties of a swipeable page container.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PagerProps {
    /// The number of pages.
    pub pages: usize,
    /// The index of the selected page.
    pub selected: usize,
    /// Reported with the index of the page the user swiped to.
    pub on_select: Handler<usize>,
}

/// A native container that shows one page at a time and lets the user
/// swipe sideways to the next. For onboarding screens, a gallery, or the
/// pages behind tabs.
///
/// On Android it is a `KrabikPager`, a `FrameLayout` that scrolls its pages
/// and snaps to them; on iOS a paging `UIScrollView`. Each child is one page,
/// laid out by Rust as large as the pager.
///
/// The pager fills the width of its parent. Its pages fill its height, so
/// give it one, with [`height`](Self::height) or [`grow`](Self::grow).
///
/// The application owns the selection: [`on_select`](Self::on_select)
/// reports the page a swipe settled on, and [`selected`](Self::selected)
/// scrolls there. Changing `selected` does not report back.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Page(usize) }
/// # let page = 0;
/// let pager: Widget<Msg> = Pager::new()
///     .selected(page)
///     .on_select(Msg::Page)
///     .height(320)
///     .child(Text::new("One"))
///     .child(Text::new("Two"))
///     .child(Text::new("Three"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Page(usize) }
/// # let page = 0;
/// let pager: Widget<Msg> = view! {
///     Pager(selected: page, on_select: Msg::Page, height: 320) {
///         Text("One")
///         Text("Two")
///         Text("Three")
///     }
/// };
/// ```
pub struct Pager<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Pager<M> {
    /// Creates an empty pager that fills the available width.
    pub fn new() -> Self {
        let mut element = RawWidget::container(WidgetKind::Pager(PagerProps::default()));
        element.style.width = Length::Percent(1.0);
        Self(element, PhantomData)
    }

    /// Sets the selected page index. Changing it scrolls the native pager
    /// to that page in place; the pages keep their state.
    pub fn selected(mut self, index: usize) -> Self {
        if let WidgetKind::Pager(props) = &mut self.0.kind {
            props.selected = index;
        }
        self
    }

    /// Reports the index of the page the user swiped to.
    pub fn on_select(mut self, message: impl Fn(usize) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Pager(props) = &mut self.0.kind {
            props.on_select = Handler::new(message);
        }
        self
    }

    /// Appends one page.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> Default for Pager<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Pager<M>> for Widget<M> {
    fn from(component: Pager<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A [`TabBar`] above a [`Pager`] that share one selection: tapping a tab
/// scrolls to its page, and swiping a page selects its tab.
///
/// It is a [`Column`](crate::ui::Column) of the two, so on each platform it
/// is the native views of [`TabBar`] and [`Pager`]. It fills the width of its
/// parent; the pager takes the height left under the 48 point bar, so give
/// the tabs view a height.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Tab(usize) }
/// # let tab = 0;
/// let view: Widget<Msg> = TabsView::new(["Overview", "Details"])
///     .selected(tab)
///     .on_select(Msg::Tab)
///     .height(360)
///     .child(Text::new("Overview page"))
///     .child(Text::new("Details page"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Tab(usize) }
/// # let tab = 0;
/// let view: Widget<Msg> = view! {
///     TabsView(["Overview", "Details"], selected: tab, on_select: Msg::Tab, height: 360) {
///         Text("Overview page")
///         Text("Details page")
///     }
/// };
/// ```
pub struct TabsView<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> TabsView<M> {
    /// Creates a tabs view with the given labels and no pages.
    pub fn new(tabs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let column = Column::<M>::new()
            .width_percent(1.0)
            .child(TabBar::new(tabs))
            .child(Pager::new().grow(1.0));
        Self(column.0, PhantomData)
    }

    /// Sets the selected tab and page.
    pub fn selected(mut self, index: usize) -> Self {
        if let Some(bar) = self.0.children.first_mut()
            && let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut bar.kind
        {
            props.selected = index;
        }
        if let Some(pager) = self.0.children.get_mut(1)
            && let WidgetKind::Pager(props) = &mut pager.kind
        {
            props.selected = index;
        }
        self
    }

    /// Reports the index the user picked, by tapping a tab or swiping a page.
    pub fn on_select(mut self, message: impl Fn(usize) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        // The tab bar and the pager report the same selection.
        let message = Arc::new(message);
        if let Some(bar) = self.0.children.first_mut()
            && let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &mut bar.kind
        {
            let message = Arc::clone(&message);
            props.on_select = Handler::new(move |index| message(index));
        }
        if let Some(pager) = self.0.children.get_mut(1)
            && let WidgetKind::Pager(props) = &mut pager.kind
        {
            props.on_select = Handler::new(move |index| message(index));
        }
        self
    }

    /// Appends one page.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        if let Some(pager) = self.0.children.get_mut(1) {
            pager.children.push(child.into().into_raw());
        }
        self
    }
}

impl<M> From<TabsView<M>> for Widget<M> {
    fn from(component: TabsView<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(Pager);
style_builder!(TabsView);
