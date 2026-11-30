//! The `containers` widgets: properties and builder.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::style::IntoPoints;
use crate::widget::{RawWidget, Widget, WidgetKind, style_builder};

/// A container that lays its children out top to bottom: the usual way to
/// stack a screen's parts.
///
/// A column is a layout node, not a native view. The Rust layout places its
/// children and they are added to the nearest native parent. It gets a view
/// of its own only when it paints something or carries something only a
/// view can (a background, a gradient, corners, a border, an opacity below
/// one, an elevation, an `accessibility_label`, a `tooltip` or an
/// animation): a `FrameLayout` on Android, a `UIView` on iOS.
///
/// It is as tall as its children and the [`spacing`](Self::spacing) between
/// them, and as wide as its widest child. Its children stretch to its width
/// unless [`align_items`](Self::align_items) says otherwise.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let form: Widget = Column::new()
///     .spacing(12)
///     .padding(16)
///     .child(Text::new("Sign in").size(22).bold())
///     .child(Text::new("Use the account you made on the website."))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let form: Widget = view! {
///     Column(spacing: 12, padding: 16) {
///         Text("Sign in", size: 22, bold)
///         Text("Use the account you made on the website.")
///     }
/// };
/// ```
pub struct Column<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Column<M> {
    /// Creates an empty column.
    pub fn new() -> Self {
        Self(RawWidget::container(WidgetKind::Column), PhantomData)
    }

    /// Sets the space between children.
    pub fn spacing(mut self, value: impl IntoPoints) -> Self {
        self.0.style.gap = value.into_points();
        self
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> Default for Column<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Column<M>> for Widget<M> {
    fn from(component: Column<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A container that lays its children out left to right: a label beside a
/// control, a few buttons side by side.
///
/// Like a [`Column`] it is a layout node with no native view of its own,
/// unless it paints something: then it is a `FrameLayout` on Android and a
/// `UIView` on iOS.
///
/// It is as wide as its children and the [`spacing`](Self::spacing) between
/// them, and as tall as its tallest child. Its children stretch to its
/// height unless [`align_items`](Self::align_items) says otherwise. A
/// [`Spacer`] or `.grow(1)` on a child takes the width that is left. The
/// children stay on one line; [`Wrap`] continues on the next.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let row: Widget = Row::new()
///     .spacing(8)
///     .align_items(Align::Center)
///     .child(Text::new("Total"))
///     .child(Spacer::new())
///     .child(Text::new("12.50").bold())
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let row: Widget = view! {
///     Row(spacing: 8, align_items: Align::Center) {
///         Text("Total")
///         Spacer
///         Text("12.50", .bold)
///     }
/// };
/// ```
pub struct Row<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Row<M> {
    /// Creates an empty row.
    pub fn new() -> Self {
        Self(RawWidget::container(WidgetKind::Row), PhantomData)
    }

    /// Sets the space between children.
    pub fn spacing(mut self, value: impl IntoPoints) -> Self {
        self.0.style.gap = value.into_points();
        self
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> Default for Row<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Row<M>> for Widget<M> {
    fn from(component: Row<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A row that continues on a new line when its children do not fit: tags,
/// chips, filters.
///
/// It is a [`Row`] that wraps, so it is a layout node with no native view
/// unless it paints something (then a `FrameLayout` on Android, a `UIView`
/// on iOS).
///
/// It needs a width to wrap at, which it has wherever a column would stretch
/// it. Each line is as tall as its tallest child, and the children keep
/// their own height and sit at the top of their line.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let tags: Widget = Wrap::new()
///     .spacing(8)
///     .run_spacing(8)
///     .child(Chip::new("Rust"))
///     .child(Chip::new("Kotlin"))
///     .child(Chip::new("Swift"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let tags: Widget = view! {
///     Wrap(spacing: 8, run_spacing: 8) {
///         Chip("Rust")
///         Chip("Kotlin")
///         Chip("Swift")
///     }
/// };
/// ```
pub struct Wrap<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Wrap<M> {
    /// Creates an empty wrapping row.
    pub fn new() -> Self {
        let mut element = RawWidget::container(WidgetKind::Row);
        element.style.wrap = true;
        // A child keeps its own height in a line that is taller.
        element.style.align_items = crate::style::Align::Start;
        Self(element, PhantomData)
    }

    /// Sets the space between children on a line, and between lines unless
    /// [`run_spacing`](Self::run_spacing) says otherwise.
    pub fn spacing(mut self, value: impl IntoPoints) -> Self {
        self.0.style.gap = value.into_points();
        self
    }

    /// Sets the space between lines.
    pub fn run_spacing(mut self, value: impl IntoPoints) -> Self {
        self.0.style.run_gap = Some(value.into_points());
        self
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> Default for Wrap<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Wrap<M>> for Widget<M> {
    fn from(component: Wrap<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// A container whose children lie on top of each other, the first at the
/// back: a caption over a picture, a badge on a corner.
///
/// It is a layout node with no native view unless it paints something
/// (then a `FrameLayout` on Android, a `UIView` on iOS); its children's views
/// are added in order, so a later child is drawn above an earlier one.
///
/// The stack is as large as its largest child, unless it is given a size.
/// Every child fills it by default; `.align_items(Align::Center)` (or
/// `Start`, `End`) keeps the children at their own size and places them
/// there on both axes. A child with
/// [`.positioned(Inset)`](Container::positioned) is held at distances from the
/// stack's edges instead, and does not count for the stack's size. Another
/// way to put a child in a corner is to let it fill the stack and arrange
/// its content with rows, columns and spacers:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let cover: Widget = Stack::new()
///     .child(Image::new(ImageSource::asset("cover.webp")))
///     .child(
///         Column::new()
///             .padding(12)
///             .child(Spacer::new())
///             .child(Text::new("Caption").color(Color::fixed(0xFFFF_FFFF))),
///     )
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let cover: Widget = view! {
///     Stack {
///         Image(ImageSource::asset("cover.webp"))
///         Column(padding: 12) {
///             Spacer
///             Text("Caption", color: Color::fixed(0xFFFF_FFFF))
///         }
///     }
/// };
/// ```
///
/// A dot held at the top right corner of an avatar:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let avatar: Widget = Stack::new()
///     .child(Avatar::initials("RW"))
///     .child(
///         Container::new()
///             .width(10)
///             .height(10)
///             .corner_radius(5)
///             .background(0xFF2E_7D32)
///             .positioned(Inset::new().top(0).right(0)),
///     )
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let avatar: Widget = view! {
///     Stack {
///         Avatar::initials("RW")
///         Container(
///             width: 10,
///             height: 10,
///             corner_radius: 5,
///             background: 0xFF2E_7D32,
///             positioned: Inset::new().top(0).right(0),
///         )
///     }
/// };
/// ```
pub struct Stack<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Stack<M> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Self(RawWidget::container(WidgetKind::Stack), PhantomData)
    }

    /// Adds a child on top of the ones added before.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }
}

impl<M> Default for Stack<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Stack<M>> for Widget<M> {
    fn from(component: Stack<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// Empty space that grows to fill the available room: it pushes the
/// children after it to the end of a [`Row`] or a [`Column`].
///
/// It is a node with `.grow(1)` and no content. It has no native view
/// unless it paints something; then it is a plain `View` on Android and a
/// `UIView` on iOS.
///
/// It takes its share of the space left on its parent's main axis, and is
/// zero long when nothing is left, for example in a column that is as tall
/// as its children or inside a [`ScrollView`](crate::ui::ScrollView). Given
/// a `height` (in a column) or a `width` (in a row) and `.grow(0)` it is a
/// fixed gap.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// let toolbar: Widget = Row::new()
///     .child(Text::new("Inbox").bold())
///     .child(Spacer::new())
///     .child(Text::new("3 unread"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// let toolbar: Widget = view! {
///     Row {
///         Text("Inbox", .bold)
///         Spacer
///         Text("3 unread")
///     }
/// };
/// ```
pub struct Spacer<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Spacer<M> {
    /// Creates a spacer that grows into the remaining space.
    pub fn new() -> Self {
        let mut element = RawWidget::leaf(WidgetKind::Spacer);
        element.style.grow = 1.0;
        Self(element, PhantomData)
    }
}

impl<M> Default for Spacer<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Spacer<M>> for Widget<M> {
    fn from(component: Spacer<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

/// Platform-independent properties of a container node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerProps {
    /// Sends its message when the container is tapped.
    pub on_tap: Handler<()>,
    /// Sends its message when the container is pressed and held.
    pub on_long_press: Handler<()>,
    /// The menu the container opens, on a tap or on a long press.
    pub menu: Option<crate::widgets::MenuProps>,
    /// Sends its message when the container is tapped twice in quick
    /// succession.
    pub on_double_tap: Handler<()>,
    /// Sends a message for every step of a drag.
    pub on_drag: Handler<crate::widgets::Drag>,
    /// The one direction a drag may go in, or `None` for any.
    pub drag_axis: Option<crate::widgets::Axis>,
    /// Sends a message for every step of a pinch.
    pub on_pinch: Handler<crate::widgets::Pinch>,
}

impl ContainerProps {
    pub(crate) fn map_messages(&mut self, wrap: &crate::message::MessageMap) {
        self.on_tap.map(wrap);
        self.on_long_press.map(wrap);
        self.on_double_tap.map(wrap);
        self.on_drag.map(wrap);
        self.on_pinch.map(wrap);
        if let Some(menu) = &mut self.menu {
            menu.map_messages(wrap);
        }
    }
}

/// A box around its content that can be tapped.
///
/// A container always has a native view, so it is the widget to reach for
/// when a whole card or a whole row of a list should react to a tap, a long
/// press or open a menu. On Android it is a `FrameLayout` with a click and
/// a long-click listener; on iOS a `UIView` with a tap and a long-press
/// gesture recognizer. Either only reacts while a handler or a menu is set.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Note { id: u32, title: String }
/// # let note = Note { id: 1, title: "Shopping".into() };
/// let card: Widget<Msg> = Container::new()
///     .padding(16)
///     .background(Color::SURFACE)
///     .corner_radius(12)
///     .on_tap(Msg::Open(note.id))
///     .child(Row::new().child(Text::new(&note.title)).child(Spacer::new()))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Open(u32) }
/// # struct Note { id: u32, title: String }
/// # let note = Note { id: 1, title: "Shopping".into() };
/// let card: Widget<Msg> = view! {
///     Container(
///         padding: 16,
///         background: Color::SURFACE,
///         corner_radius: 12,
///         on_tap: Msg::Open(note.id),
///     ) {
///         Row {
///             Text(&note.title)
///             Spacer
///         }
///     }
/// };
/// ```
///
/// It usually has one child. More than one are laid out as in a
/// [`Column`], and the container is as large as they need. A control inside
/// it, such as a [`Button`](crate::ui::Button), keeps its own taps; the
/// container receives the ones that land elsewhere.
///
/// # Gestures
///
/// Besides taps, a container can report a double tap
/// ([`on_double_tap`](Self::on_double_tap)), a drag
/// ([`on_drag`](Self::on_drag)) and a two-finger pinch that scales and
/// turns ([`on_pinch`](Self::on_pinch)). On iOS they are UIKit's tap, pan,
/// pinch and rotation recognizers; on Android a touch listener on the
/// container's view. A drag and a pinch send one message per step, each
/// with the whole gesture so far; see [`Drag`](crate::ui::Drag) and
/// [`Pinch`](crate::ui::Pinch).
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// #[derive(Clone, Debug, PartialEq)]
/// enum Msg { Dragged(Drag), Pinched(Pinch), Reset }
///
/// let card: Widget<Msg> = Container::new()
///     .on_drag(Msg::Dragged)
///     .drag_axis(Axis::Horizontal)
///     .on_pinch(Msg::Pinched)
///     .on_double_tap(Msg::Reset)
///     .child(Text::new("Swipe me"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)]
/// # enum Msg { Dragged(Drag), Pinched(Pinch), Reset }
/// let card: Widget<Msg> = view! {
///     Container(
///         on_drag: Msg::Dragged,
///         drag_axis: Axis::Horizontal,
///         on_pinch: Msg::Pinched,
///         on_double_tap: Msg::Reset,
///     ) {
///         Text("Swipe me")
///     }
/// };
/// ```
///
/// A drag with an axis lets a scroll view around the container keep the
/// other direction. A drag that may go any way takes every touch that
/// starts on the container, so a scroll view around it does not scroll from
/// there. With a double-tap handler, a single tap is reported only once it
/// is clear that no second tap follows.
pub struct Container<M = ()>(pub(crate) RawWidget, pub(crate) PhantomData<fn() -> M>);

impl<M> Container<M> {
    /// Creates an empty container.
    pub fn new() -> Self {
        Self(
            RawWidget::container(WidgetKind::Container(ContainerProps::default())),
            PhantomData,
        )
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Widget<M>>) -> Self {
        self.0.children.push(child.into().into_raw());
        self
    }

    /// Sends `message` when the container is tapped.
    pub fn on_tap(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_tap = Handler::new(move |()| message.clone());
        }
        self
    }

    /// Sets the erased tap handler; for widgets that are built from a
    /// container.
    pub(crate) fn handler(mut self, on_tap: Handler<()>) -> Self {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_tap = on_tap;
        }
        self
    }

    /// Sends `message` when the container is pressed and held.
    pub fn on_long_press(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_long_press = Handler::new(move |()| message.clone());
        }
        self
    }
}

impl<M> Container<M> {
    /// Sends `message` when the container is tapped twice in quick
    /// succession. A tap handler then waits until it is clear that no second
    /// tap follows.
    pub fn on_double_tap(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_double_tap = Handler::new(move |()| message.clone());
        }
        self
    }

    /// Sends the message `make` builds for every step of a drag: once when
    /// it starts, while the finger moves, and once when it ends or is
    /// cancelled.
    pub fn on_drag(
        mut self,
        make: impl Fn(crate::widgets::Drag) -> M + Send + Sync + 'static,
    ) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_drag = Handler::new(make);
        }
        self
    }

    /// Lets a drag start only in one direction. A scroll view around the
    /// container keeps the other one: a horizontal drag in a vertical list
    /// leaves the list scrolling.
    pub fn drag_axis(mut self, axis: crate::widgets::Axis) -> Self {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.drag_axis = Some(axis);
        }
        self
    }

    /// Sends the message `make` builds for every step of a two-finger pinch:
    /// how far the fingers moved apart and how far they turned.
    pub fn on_pinch(
        mut self,
        make: impl Fn(crate::widgets::Pinch) -> M + Send + Sync + 'static,
    ) -> Self
    where
        M: 'static,
    {
        if let WidgetKind::Container(props) = &mut self.0.kind {
            props.on_pinch = Handler::new(make);
        }
        self
    }
}

impl<M> Default for Container<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Container<M>> for Widget<M> {
    fn from(component: Container<M>) -> Self {
        Widget::from_raw(component.0)
    }
}

style_builder!(Container);
style_builder!(Stack);
style_builder!(Column);
style_builder!(Row);
style_builder!(Wrap);
style_builder!(Spacer);
