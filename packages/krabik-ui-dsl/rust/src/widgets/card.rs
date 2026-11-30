//! The `card` widget: a raised surface around related content.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::style::{Color, EdgeInsets};
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};
use crate::widgets::ContainerProps;

/// A rounded, slightly raised surface around related content: one note in
/// a list, one setting group, one result.
///
/// It is a [`Container`](crate::ui::Container) with a look: the surface
/// color, a corner radius of 12, a padding of 16 and an elevation of 1. Every
/// one of them can be replaced with the usual style methods. On Android it is
/// a `FrameLayout` with a native elevation shadow; on iOS a `UIView` with a
/// layer shadow.
///
/// Its children are laid out as in a column, and it is as large as they need
/// plus the padding. In a column it is stretched to the column's width.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Note { id: u32, title: String, summary: String }
/// # let note = Note { id: 1, title: "Groceries".into(), summary: "Milk, eggs".into() };
/// let card: Widget<Msg> = Card::new()
///     .spacing(4)
///     .on_tap(Msg::Open(note.id))
///     .child(Text::new(&note.title).bold())
///     .child(Text::new(&note.summary).color(Color::SECONDARY_TEXT))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Note { id: u32, title: String, summary: String }
/// # let note = Note { id: 1, title: "Groceries".into(), summary: "Milk, eggs".into() };
/// let card: Widget<Msg> = view! {
///     Card(spacing: 4, on_tap: Msg::Open(note.id)) {
///         Text(&note.title, .bold)
///         Text(&note.summary, color: Color::SECONDARY_TEXT)
///     }
/// };
/// ```
pub struct Card<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Card<M> {
    /// Creates an empty card.
    pub fn new() -> Self {
        let mut element = RawWidget::container(WidgetKind::Container(ContainerProps::default()));
        element.style.background = Some(Color::SURFACE);
        element.style.corner_radius = 12.0;
        element.style.padding = EdgeInsets::all(16.0);
        element.style.elevation = 1.0;
        Self(element, PhantomData)
    }

    /// Appends a child. Children are laid out as in a column.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }

    /// Sets the space between children.
    pub fn spacing(mut self, value: impl crate::style::IntoPoints) -> Self {
        self.0.style.gap = value.into_points();
        self
    }

    /// Sends `message` when the card is tapped.
    pub fn on_tap(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_tap = Handler::new(move |()| message.clone());
        }
        self
    }
}

impl<M> Default for Card<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Card<M>> for Widget<M> {
    fn from(component: Card<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(Card);
