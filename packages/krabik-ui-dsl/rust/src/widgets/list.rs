//! The `list` widget: properties and builder.

use std::marker::PhantomData;

use crate::message::{Handler, MessageMap};
use crate::style::{IntoPoints, Length};
use crate::widget::{RawWidget, Widget, WidgetKind};
use crate::widgets::Refresh;
use std::fmt;
use std::sync::Arc;

/// How a [`List`] materializes its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ListMode {
    /// Window the content inside a native scroll container (default).
    #[default]
    Windowed,
    /// Let a native recycler own scrolling and view recycling.
    Recycled,
}

/// The item source of a virtualized [`List`].
///
/// Keys and rows are closures so the runtime can materialize only the items in
/// the window. They must be `Send + Sync` because the app may render on any
/// thread.
#[derive(Clone)]
pub(crate) struct ListProps {
    pub(crate) item_count: usize,
    pub(crate) mode: ListMode,
    pub(crate) item_height: Option<f32>,
    pub(crate) estimated_height: f32,
    pub(crate) buffer: usize,
    /// The item revision, when the application supplies one.
    pub(crate) revision: Option<u64>,
    /// Cross-fade duration for a holder rebind, in milliseconds.
    pub(crate) row_transition_ms: u32,
    /// Pull-to-refresh.
    pub(crate) refresh: Refresh,
    pub(crate) keys: Arc<dyn Fn(usize) -> String + Send + Sync>,
    pub(crate) rows: Arc<dyn Fn(usize) -> RawWidget + Send + Sync>,
    /// Reports the index of a row the user swiped away.
    pub(crate) on_dismiss: Handler<usize>,
    /// Reports where a row was dragged from and to.
    pub(crate) on_reorder: Handler<(usize, usize)>,
    /// Says which items are headers that stay at the top while their
    /// section scrolls.
    pub(crate) sticky: Option<Arc<dyn Fn(usize) -> bool + Send + Sync>>,
}

impl fmt::Debug for ListProps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListProps")
            .field("mode", &self.mode)
            .field("item_count", &self.item_count)
            .field("item_height", &self.item_height)
            .field("buffer", &self.buffer)
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
}

impl PartialEq for ListProps {
    /// Row sources are opaque; two lists are equal when their visible
    /// configuration matches and they share the same item source.
    fn eq(&self, other: &Self) -> bool {
        self.mode == other.mode
            && self.item_count == other.item_count
            && self.item_height == other.item_height
            && self.buffer == other.buffer
            && self.revision == other.revision
            && self.row_transition_ms == other.row_transition_ms
            && self.refresh == other.refresh
            && self.on_dismiss.is_set() == other.on_dismiss.is_set()
            && self.on_reorder.is_set() == other.on_reorder.is_set()
            && self.sticky.is_some() == other.sticky.is_some()
            && Arc::ptr_eq(&self.keys, &other.keys)
    }
}

impl ListProps {
    /// Re-wraps the messages of every row the list builds.
    pub(crate) fn map_messages(&mut self, wrap: &MessageMap) {
        self.refresh.on_refresh.map(wrap);
        self.on_dismiss.map(wrap);
        self.on_reorder.map(wrap);
        let rows = Arc::clone(&self.rows);
        let wrap = Arc::clone(wrap);
        self.rows = Arc::new(move |index| {
            let mut row = rows(index);
            row.map_messages(&wrap);
            row
        });
    }
}

/// Derives the key of one list item.
type KeyBuilder<T> = Box<dyn Fn(&T) -> String + Send + Sync>;

/// Builds the widget of one list item.
type RowBuilder<T> = Box<dyn Fn(&T) -> RawWidget + Send + Sync>;

/// Makes the handler of an event on one item, once the items are known.
type ItemHandler<T> = Box<dyn FnOnce(Arc<Vec<T>>) -> Handler<usize> + Send + Sync>;

/// Says whether an item is a header that stays at the top.
type StickyTest<T> = Box<dyn Fn(&T) -> bool + Send + Sync>;

/// A virtualized vertical list, for any number of similar rows: messages,
/// contacts, search results.
///
/// Only the rows around the viewport are turned into widgets and native
/// views; the rest of the content is empty space, so the scroll extent and the
/// scrollbar still reflect every item. By default the list is windowed: on
/// Android a `ScrollView`, on iOS a `UIScrollView`, holding the visible rows
/// as ordinary views. A [`recycled`](Self::recycled) list is the platform's
/// recycler instead: a `RecyclerView` on Android, a `UICollectionView` on
/// iOS. With [`on_refresh`](Self::on_refresh) it offers pull-to-refresh
/// (`SwipeRefreshLayout`, `UIRefreshControl`).
///
/// The list is as wide as its parent and grows into the height its parent
/// leaves. It has no size or style methods of its own, so give it a bounded
/// area by placing it in a sized or growing container. Rows are 56 points
/// high until they are measured, unless [`item_height`](Self::item_height)
/// fixes them.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use std::sync::Arc;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Contact { id: u32, name: String }
/// # let contacts: Arc<Vec<Contact>> = Arc::new(Vec::new());
/// let list: Widget<Msg> = Column::new()
///     .height(400)
///     .child(
///         List::new(contacts.clone())
///             .item_height(48)
///             .key(|contact| contact.id.to_string())
///             .row(|contact| {
///                 Container::new()
///                     .padding(12)
///                     .on_tap(Msg::Open(contact.id))
///                     .child(Text::new(&contact.name))
///                     .into()
///             }),
///     )
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # use std::sync::Arc;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Contact { id: u32, name: String }
/// # let contacts: Arc<Vec<Contact>> = Arc::new(Vec::new());
/// let list: Widget<Msg> = view! {
///     Column(height: 400) {
///         List(
///             contacts.clone(),
///             item_height: 48,
///             key: |contact| contact.id.to_string(),
///             row: |contact| view! {
///                 Container(padding: 12, on_tap: Msg::Open(contact.id)) {
///                     Text(&contact.name)
///                 }
///             },
///         )
///     }
/// };
/// ```
///
/// Keys must be unique among the items; they keep a row's native view alive
/// while it scrolls through the window. [`key`](Self::key) and
/// [`row`](Self::row) must be set; converting the list into a [`Widget`]
/// panics otherwise.
pub struct List<T, M = ()> {
    message: PhantomData<fn() -> M>,
    items: Arc<Vec<T>>,
    mode: ListMode,
    item_height: Option<f32>,
    estimated_height: f32,
    buffer: usize,
    revision: Option<u64>,
    row_transition_ms: u32,
    refresh: Refresh,
    key: Option<KeyBuilder<T>>,
    row: Option<RowBuilder<T>>,
    on_dismiss: Option<ItemHandler<T>>,
    on_reorder: Handler<(usize, usize)>,
    sticky: Option<StickyTest<T>>,
}

impl<T: Send + Sync + 'static, M> List<T, M> {
    /// Creates a list over the given items.
    ///
    /// Pass an `Arc<Vec<_>>` to avoid copying the data on every rebuild.
    pub fn new(items: impl Into<Arc<Vec<T>>>) -> Self {
        Self {
            message: PhantomData,
            items: items.into(),
            mode: ListMode::Windowed,
            item_height: None,
            estimated_height: 56.0,
            buffer: 3,
            revision: None,
            row_transition_ms: 0,
            refresh: Refresh::default(),
            key: None,
            row: None,
            on_dismiss: None,
            on_reorder: Handler::none(),
            sticky: None,
        }
    }

    /// Fixes every row to the same height.
    ///
    /// Without it the list measures each row and caches the result, which
    /// tolerates mixed row heights at the cost of a measurement pass.
    pub fn item_height(mut self, height: impl IntoPoints) -> Self {
        self.item_height = Some(height.into_points().max(1.0));
        self
    }

    /// Uses a native recycler for scrolling and view recycling.
    ///
    /// On Android this swaps the windowed scroll container for a `RecyclerView`
    /// and on iOS for a `UICollectionView`. `item_height` is optional: with it
    /// the holder has a fixed height, without it Rust measures each row and the
    /// holder wraps the content.
    ///
    /// Recycled rows are rebuilt by diffing the previous tree of their holder,
    /// so they may contain any widget. A new render revision rebinds the
    /// attached rows, which is how application state changes reach a row. A
    /// focused field keeps its logical focus across recycling and regains it
    /// when its row is bound again.
    pub fn recycled(mut self) -> Self {
        self.mode = ListMode::Recycled;
        self
    }

    /// Cross-fades a recycled row when a holder is rebound to new content.
    ///
    /// The fade is visual only: the holder is updated immediately and stays
    /// available for reuse. `0` (the default) disables it. Windowed lists
    /// rebuild their rows in place and ignore this.
    pub fn row_transition(mut self, duration_ms: u32) -> Self {
        self.row_transition_ms = duration_ms;
        self
    }

    /// Sets the height assumed for rows that have not been measured yet.
    pub fn estimated_height(mut self, height: impl IntoPoints) -> Self {
        self.estimated_height = height.into_points().max(1.0);
        self
    }

    /// Materializes this many extra rows above and below the viewport.
    pub fn buffer(mut self, rows: usize) -> Self {
        self.buffer = rows;
        self
    }

    /// Declares a revision of the item sequence.
    ///
    /// Only a list without [`item_height`](Self::item_height) uses it: a
    /// fixed-height list needs no measurements to cache, and a recycled list
    /// is rebound by the runtime on every render.
    ///
    /// Change the value whenever the items, their order, or the strings their
    /// keys derive from change. The runtime caches row heights and prefix sums
    /// per revision, so an unchanged revision makes a rebuild cost only the
    /// visible rows instead of re-keying the whole list. It must also change
    /// when a different list takes over the same position in the tree (for
    /// example after a screen swap).
    ///
    /// Without it the list stays correct but is fully re-keyed on every build,
    /// which caps it at hundreds of rows.
    pub fn revision(mut self, revision: u64) -> Self {
        self.revision = Some(revision);
        self
    }

    /// Shows the refresh indicator while `refreshing` is true; see
    /// [`on_refresh`](Self::on_refresh).
    pub fn refreshing(mut self, refreshing: bool) -> Self {
        self.refresh.refreshing = refreshing;
        self
    }

    /// Derives the stable, unique key of an item.
    pub fn key(mut self, key: impl Fn(&T) -> String + Send + Sync + 'static) -> Self {
        self.key = Some(Box::new(key));
        self
    }

    /// Builds the widget of one item. Called only for visible items.
    pub fn row(mut self, row: impl Fn(&T) -> Widget<M> + Send + Sync + 'static) -> Self {
        self.row = Some(Box::new(move |item| row(item).into_raw()));
        self
    }

    /// Keeps the items for which `is_header` is true at the top of the list
    /// while the items after them scroll, until the next header pushes them
    /// out: section headers.
    ///
    /// A header is an ordinary item with an ordinary row. Only a
    /// [`recycled`](Self::recycled) list pins it; the pinned copy is a
    /// picture of the row and does not react to touches.
    pub fn sticky_header(mut self, is_header: impl Fn(&T) -> bool + Send + Sync + 'static) -> Self {
        self.sticky = Some(Box::new(is_header));
        self
    }
}

impl<T: Send + Sync + 'static, M: 'static> List<T, M> {
    /// Lets the user swipe a row off the list, and reports which item it
    /// was.
    ///
    /// ```rust
    /// # use krabik_ui_dsl::ui::*;
    /// # #[derive(Clone, Debug, PartialEq)] enum Msg { Delete(u32) }
    /// # struct Note { id: u32, title: String }
    /// # let notes: std::sync::Arc<Vec<Note>> = std::sync::Arc::new(Vec::new());
    /// let list: List<Note, Msg> = List::new(notes.clone())
    ///     .recycled()
    ///     .key(|note| note.id.to_string())
    ///     .row(|note| Text::new(&note.title).padding(12).into())
    ///     .on_dismiss(|note| Msg::Delete(note.id));
    /// ```
    ///
    /// The list is the application's state: the row comes back unless
    /// `update` removes the item. Only a [`recycled`](Self::recycled) list
    /// can be swiped.
    pub fn on_dismiss(mut self, message: impl Fn(&T) -> M + Send + Sync + 'static) -> Self {
        self.on_dismiss = Some(Box::new(move |items: Arc<Vec<T>>| {
            Handler::new(move |index: usize| message(&items[index]))
        }));
        self
    }

    /// Lets the user drag a row to another place after a long press, and
    /// reports the index it came from and the index it was dropped at.
    ///
    /// ```rust
    /// # use krabik_ui_dsl::ui::*;
    /// # #[derive(Clone, Debug, PartialEq)] enum Msg { Move { from: usize, to: usize } }
    /// # let items: Vec<String> = vec!["a".into(), "b".into()];
    /// let list: List<String, Msg> = List::new(items)
    ///     .recycled()
    ///     .item_height(48)
    ///     .key(|item| item.clone())
    ///     .row(|item| Text::new(item).into())
    ///     .on_reorder(|from, to| Msg::Move { from, to });
    /// ```
    ///
    /// In `update`, `let item = items.remove(from); items.insert(to, item);`
    /// is the whole move. The rows return to their order unless `update`
    /// does it. Only a [`recycled`](Self::recycled) list can be reordered,
    /// and it should have an [`item_height`](Self::item_height).
    pub fn on_reorder(
        mut self,
        message: impl Fn(usize, usize) -> M + Send + Sync + 'static,
    ) -> Self {
        self.on_reorder = Handler::new(move |(from, to): (usize, usize)| message(from, to));
        self
    }
}

impl<T: Send + Sync + 'static, M: Clone + Send + Sync + 'static> List<T, M> {
    /// Sends `message` when the user pulls the list down past its top: the
    /// platform's pull-to-refresh, for windowed and recycled lists alike.
    ///
    /// Show the indicator for as long as the refresh takes with
    /// [`refreshing`](Self::refreshing).
    pub fn on_refresh(mut self, message: M) -> Self {
        self.refresh.on_refresh = Handler::new(move |()| message.clone());
        self
    }
}

impl<T: Send + Sync + 'static, M> From<List<T, M>> for Widget<M> {
    fn from(list: List<T, M>) -> Self {
        let key = list.key.expect("List::key must be set");
        let row = list.row.expect("List::row must be set");
        let items = list.items;

        let keys = {
            let items = Arc::clone(&items);
            Arc::new(move |index: usize| key(&items[index]))
                as Arc<dyn Fn(usize) -> String + Send + Sync>
        };
        let rows = {
            let items = Arc::clone(&items);
            Arc::new(move |index: usize| row(&items[index]))
                as Arc<dyn Fn(usize) -> RawWidget + Send + Sync>
        };

        let mut element = RawWidget::container(WidgetKind::List(ListProps {
            item_count: items.len(),
            mode: list.mode,
            item_height: list.item_height,
            estimated_height: list.estimated_height,
            buffer: list.buffer,
            revision: list.revision,
            row_transition_ms: list.row_transition_ms,
            refresh: list.refresh,
            keys,
            rows,
            on_dismiss: match list.on_dismiss {
                Some(make) => make(Arc::clone(&items)),
                None => Handler::none(),
            },
            on_reorder: list.on_reorder,
            sticky: list.sticky.map(|is_header| {
                let items = Arc::clone(&items);
                Arc::new(move |index: usize| items.get(index).is_some_and(&is_header))
                    as Arc<dyn Fn(usize) -> bool + Send + Sync>
            }),
        }));
        // A list is a scroll region: it grows into the space its flex parent
        // leaves and spans the cross axis.
        element.style.width = Length::Percent(1.0);
        element.style.grow = 1.0;
        Widget::from_raw(element)
    }
}

impl<T: Send + Sync + 'static> From<List<T, ()>> for RawWidget {
    fn from(list: List<T, ()>) -> Self {
        Widget::from(list).into_raw()
    }
}
