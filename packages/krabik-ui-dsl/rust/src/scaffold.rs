//! The layout of one screen: an app bar, a body and the native pieces around
//! them.
//!
//! A [`Scaffold`] is a widget. Placed at the root of a screen (the widget
//! returned from [`Component::view`](crate::app::Component::view) or
//! [`App::screen`](crate::app::App::screen)), its body is ordinary
//! Rust-rendered content and everything else is native chrome that the
//! platform draws around it: the app bar, the bottom navigation bar, a
//! floating action button, a navigation drawer and a snackbar. Each of them
//! reports back with one of the application's messages.
//!
//! The chrome is not laid out by the widget tree, so only the root of a
//! screen can have it. A scaffold anywhere else shows just its body.
//!
//! The drawer and the snackbar are described by state, like a
//! [`Dialog`](crate::presentation::Dialog): the scaffold contains them while
//! they should be visible, and the platform's own dismissal (a swipe, a
//! timeout) is reported as a message so the application can update its
//! state.

use std::marker::PhantomData;

use crate::message::{Handler, MessageMap};
use crate::ui::Icon;
use crate::widget::{RawWidget, Widget, WidgetKind};
use crate::widgets::Column;

pub use crate::navigation::{BottomNavItem, BottomNavigation};

/// One screen: a body and the native chrome around it.
///
/// The chrome pieces are settings and the body is the child:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Compose }
/// # let unread = 0;
/// let inbox: Widget<Msg> = Scaffold::new()
///     .app_bar(AppBar::new("Inbox"))
///     .floating_action_button(Fab::new("Compose").on_click(Msg::Compose))
///     .body(
///         Column::new()
///             .padding(16)
///             .child(Text::new(format!("{unread} unread"))),
///     )
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Compose }
/// # let unread = 0;
/// let inbox: Widget<Msg> = view! {
///     Scaffold(
///         app_bar: AppBar::new("Inbox"),
///         floating_action_button: Fab::new("Compose").on_click(Msg::Compose),
///     ) {
///         Column(padding: 16) {
///             Text(format!("{unread} unread"))
///         }
///     }
/// };
/// ```
pub struct Scaffold<M = ()> {
    /// The native bar at the top, if the screen has one.
    pub app_bar: Option<AppBar<M>>,
    /// The content of the screen.
    pub body: Widget<M>,
    /// The native bottom navigation bar, if any.
    pub bottom_navigation: Option<BottomNavigation<M>>,
    /// The floating action button, if any.
    pub floating_action_button: Option<Fab<M>>,
    /// The navigation drawer, if any.
    pub drawer: Option<Drawer<M>>,
    /// The snackbar being shown, if any.
    pub snackbar: Option<Snackbar<M>>,
}

impl<M> Scaffold<M> {
    /// Creates a screen with an empty body and no chrome.
    pub fn new() -> Self {
        Self {
            app_bar: None,
            body: Column::new().into(),
            bottom_navigation: None,
            floating_action_button: None,
            drawer: None,
            snackbar: None,
        }
    }

    /// Sets the content of the screen.
    pub fn body(mut self, body: impl Into<Widget<M>>) -> Self {
        self.body = body.into();
        self
    }

    /// Shows the native app bar: the toolbar on Android, the navigation bar
    /// on iOS. Without one the screen has no bar.
    pub fn app_bar(mut self, app_bar: impl Into<Option<AppBar<M>>>) -> Self {
        self.app_bar = app_bar.into();
        self
    }

    /// Shows the native bottom navigation bar under the body.
    ///
    /// Give every top-level destination the same bar so it stays in place
    /// while the content changes.
    pub fn bottom_navigation(mut self, bar: impl Into<Option<BottomNavigation<M>>>) -> Self {
        self.bottom_navigation = bar.into();
        self
    }

    /// Shows a floating action button over the bottom corner of the body.
    pub fn floating_action_button(mut self, button: impl Into<Option<Fab<M>>>) -> Self {
        self.floating_action_button = button.into();
        self
    }

    /// Gives the screen a navigation drawer, opened from the app bar's menu
    /// button or by swiping from the leading edge.
    pub fn drawer(mut self, drawer: impl Into<Option<Drawer<M>>>) -> Self {
        self.drawer = drawer.into();
        self
    }

    /// Shows a brief message at the bottom of the screen while it is `Some`.
    pub fn snackbar(mut self, snackbar: impl Into<Option<Snackbar<M>>>) -> Self {
        self.snackbar = snackbar.into();
        self
    }

    /// Sets the content of the screen, so `view!` can give a scaffold its
    /// body as a child. Same as [`Scaffold::body`].
    pub fn child(self, body: impl Into<Widget<M>>) -> Self {
        self.body(body)
    }
}

impl<M> Default for Scaffold<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// A scaffold is a widget whose only child is its body. The handlers inside
/// are already erased.
impl<M> From<Scaffold<M>> for Widget<M> {
    fn from(scaffold: Scaffold<M>) -> Self {
        let chrome = Chrome {
            app_bar: scaffold.app_bar.map(AppBar::erase),
            bottom_navigation: scaffold.bottom_navigation.map(BottomNavigation::erase),
            floating_action_button: scaffold.floating_action_button.map(Fab::erase),
            drawer: scaffold.drawer.map(Drawer::erase),
            snackbar: scaffold.snackbar.map(Snackbar::erase),
        };
        let mut raw = RawWidget::container(WidgetKind::Scaffold(Box::new(chrome)));
        raw.children.push(scaffold.body.into_raw());
        Widget::from_raw(raw)
    }
}

impl RawWidget {
    /// The chrome of a scaffold, or `None` when this widget is not one.
    ///
    /// Only a scaffold at the root of a screen is shown with its chrome, so
    /// this is how a test reads a screen's app bar, floating action button,
    /// drawer or snackbar.
    pub fn chrome(&self) -> Option<&Chrome> {
        match &self.kind {
            WidgetKind::Scaffold(chrome) => Some(chrome),
            _ => None,
        }
    }
}

/// Splits the root of a screen into what the widget tree renders and what
/// the native controller shows. A root that is not a scaffold is all body
/// and has no chrome.
pub(crate) fn split_screen(root: RawWidget) -> (RawWidget, Chrome) {
    match root.kind {
        WidgetKind::Scaffold(chrome) => {
            let body = root
                .children
                .into_iter()
                .next()
                .unwrap_or_else(|| RawWidget::container(WidgetKind::Column));
            (body, *chrome)
        }
        _ => (root, Chrome::default()),
    }
}

/// The native chrome of a screen, with the message type erased: what a
/// [`Scaffold`] holds besides its body.
///
/// Read it from a screen with [`RawWidget::chrome`], for instance in a test:
/// `app.screen("inbox").unwrap().chrome().unwrap().snackbar`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chrome {
    /// The native bar at the top, if any.
    pub app_bar: Option<AppBar>,
    /// The native bottom navigation bar, if any.
    pub bottom_navigation: Option<BottomNavigation>,
    /// The floating action button, if any.
    pub floating_action_button: Option<Fab>,
    /// The navigation drawer, if any.
    pub drawer: Option<Drawer>,
    /// The snackbar being shown, if any.
    pub snackbar: Option<Snackbar>,
}

impl Chrome {
    /// Re-wraps every message the chrome can send; see
    /// [`Widget::map`](crate::widget::Widget::map).
    pub(crate) fn map_messages(&mut self, wrap: &MessageMap) {
        if let Some(app_bar) = &mut self.app_bar {
            for action in &mut app_bar.actions {
                action.on_tap.map(wrap);
            }
        }
        if let Some(bar) = &mut self.bottom_navigation {
            bar.on_select.map(wrap);
        }
        if let Some(fab) = &mut self.floating_action_button {
            fab.on_click.map(wrap);
        }
        if let Some(drawer) = &mut self.drawer {
            drawer.on_select.map(wrap);
            drawer.on_open.map(wrap);
            drawer.on_close.map(wrap);
        }
        if let Some(snackbar) = &mut self.snackbar {
            snackbar.on_action.map(wrap);
            snackbar.on_dismiss.map(wrap);
        }
    }
}

/// An action shown on the app bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppBarAction {
    /// The visible text. Always present.
    pub label: String,
    /// The optional icon.
    pub icon: Icon,
    /// What to tell the application when the item is tapped.
    pub on_tap: Handler<()>,
    /// Whether the action is a line of the bar's "more" menu and not a
    /// button on the bar.
    pub in_menu: bool,
}

/// Which of `actions` are lines of the "more" menu, as one bit each.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn menu_mask(actions: &[AppBarAction]) -> u64 {
    actions
        .iter()
        .take(64)
        .enumerate()
        .filter(|(_, action)| action.in_menu)
        .fold(0, |mask, (index, _)| mask | 1 << index)
}

/// The native bar at the top of a screen.
///
/// It is a setting of a [`Scaffold`]:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { New, Settings }
/// let notes: Widget<Msg> = Scaffold::new()
///     .app_bar(
///         AppBar::new("Notes")
///             .subtitle("3 notes")
///             .action("New", Msg::New)
///             .menu_item("Settings", Msg::Settings),
///     )
///     .body(Text::new("Groceries"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { New, Settings }
/// let notes: Widget<Msg> = view! {
///     Scaffold(
///         app_bar: AppBar::new("Notes")
///             .subtitle("3 notes")
///             .action("New", Msg::New)
///             .menu_item("Settings", Msg::Settings),
///     ) {
///         Text("Groceries")
///     }
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppBar<M = ()> {
    /// The title.
    pub title: String,
    /// An optional second line under the title.
    pub subtitle: Option<String>,
    /// The label of the back button, where the platform shows one.
    pub back_title: Option<String>,
    /// Trailing actions.
    pub actions: Vec<AppBarAction>,
    marker: PhantomData<fn() -> M>,
}

impl<M> AppBar<M> {
    /// Creates an app bar with a title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            back_title: None,
            actions: Vec::new(),
            marker: PhantomData,
        }
    }

    /// Sets the subtitle.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the label of the back button.
    pub fn back_title(mut self, title: impl Into<String>) -> Self {
        self.back_title = Some(title.into());
        self
    }

    fn erase(self) -> AppBar {
        AppBar {
            title: self.title,
            subtitle: self.subtitle,
            back_title: self.back_title,
            actions: self.actions,
            marker: PhantomData,
        }
    }
}

impl<M: Clone + Send + Sync + 'static> AppBar<M> {
    /// Adds a text-only action that sends `message`.
    pub fn action(self, label: impl Into<String>, message: M) -> Self {
        self.action_with_icon(label, Icon::new(), message)
    }

    /// Adds an action with an icon that sends `message`.
    pub fn action_with_icon(mut self, label: impl Into<String>, icon: Icon, message: M) -> Self {
        self.actions.push(AppBarAction {
            label: label.into(),
            icon,
            on_tap: Handler::new(move |()| message.clone()),
            in_menu: false,
        });
        self
    }

    /// Adds a line to the bar's "more" menu that sends `message`.
    ///
    /// The lines are behind one button at the end of the bar: the three
    /// dots of the toolbar on Android, an ellipsis that opens a menu on iOS.
    /// Use it for the actions that do not deserve a place on the bar.
    pub fn menu_item(mut self, label: impl Into<String>, message: M) -> Self {
        self.actions.push(AppBarAction {
            label: label.into(),
            icon: Icon::new(),
            on_tap: Handler::new(move |()| message.clone()),
            in_menu: true,
        });
        self
    }
}

/// A floating action button: the screen's main action.
///
/// Android shows a Material extended floating action button. iOS has no
/// such control, so it shows a filled capsule button in the same place.
///
/// It is a setting of a [`Scaffold`]:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Add }
/// let list: Widget<Msg> = Scaffold::new()
///     .floating_action_button(Fab::new("Add").on_click(Msg::Add))
///     .body(Text::new("Nothing here yet."))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Add }
/// let list: Widget<Msg> = view! {
///     Scaffold(floating_action_button: Fab::new("Add").on_click(Msg::Add)) {
///         Text("Nothing here yet.")
///     }
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fab<M = ()> {
    /// The text on the button, also its accessibility label.
    pub label: String,
    /// The optional icon shown before the label.
    pub icon: Icon,
    /// What to tell the application when the button is pressed.
    pub on_click: Handler<()>,
    marker: PhantomData<fn() -> M>,
}

impl<M> Fab<M> {
    /// Creates a button with a label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: Icon::new(),
            on_click: Handler::none(),
            marker: PhantomData,
        }
    }

    /// Shows an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Sends `message` when the button is pressed.
    pub fn on_click(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.on_click = Handler::new(move |()| message.clone());
        self
    }

    fn erase(self) -> Fab {
        Fab {
            label: self.label,
            icon: self.icon,
            on_click: self.on_click,
            marker: PhantomData,
        }
    }
}

/// One destination in a [`Drawer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerItem {
    /// The text label.
    pub label: String,
    /// The icon.
    pub icon: Icon,
}

impl DrawerItem {
    /// Creates an item with a label and no icon.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: Icon::new(),
        }
    }

    /// Shows an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }
}

/// A navigation drawer: a panel of destinations that slides in from the
/// leading edge.
///
/// Android shows a Material navigation drawer. iOS has no such control, so
/// it shows a side panel with the same behaviour.
///
/// The application owns whether the drawer is open: set [`Drawer::open`]
/// from state, and update that state in the `on_open` and `on_close`
/// messages, which are sent when the user opens or closes it natively.
///
/// It is a setting of a [`Scaffold`], built from the state:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Section(usize), Opened, Closed }
/// # let (open, section) = (false, 0);
/// let mail: Widget<Msg> = Scaffold::new()
///     .drawer(
///         Drawer::new([DrawerItem::new("Inbox"), DrawerItem::new("Archive")])
///             .selected(section)
///             .open(open)
///             .on_select(Msg::Section)
///             .on_open(Msg::Opened)
///             .on_close(Msg::Closed),
///     )
///     .body(Text::new("Inbox"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Section(usize), Opened, Closed }
/// # let (open, section) = (false, 0);
/// let mail: Widget<Msg> = view! {
///     Scaffold(
///         drawer: Drawer::new([DrawerItem::new("Inbox"), DrawerItem::new("Archive")])
///             .selected(section)
///             .open(open)
///             .on_select(Msg::Section)
///             .on_open(Msg::Opened)
///             .on_close(Msg::Closed),
///     ) {
///         Text("Inbox")
///     }
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawer<M = ()> {
    /// The destinations in display order.
    pub items: Vec<DrawerItem>,
    /// The index of the highlighted destination, if any.
    pub selected: Option<usize>,
    /// Whether the drawer is showing.
    pub open: bool,
    /// Reported with the index of the destination the user picked.
    pub on_select: Handler<usize>,
    /// Reported when the user opens the drawer.
    pub on_open: Handler<()>,
    /// Reported when the user closes the drawer.
    pub on_close: Handler<()>,
    marker: PhantomData<fn() -> M>,
}

impl<M> Drawer<M> {
    /// Creates a closed drawer with the given destinations.
    pub fn new(items: impl IntoIterator<Item = DrawerItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            selected: None,
            open: false,
            on_select: Handler::none(),
            on_open: Handler::none(),
            on_close: Handler::none(),
            marker: PhantomData,
        }
    }

    /// Highlights a destination.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// Sets whether the drawer is showing.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Reports the index of the destination the user picked.
    pub fn on_select(mut self, message: impl Fn(usize) -> M + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.on_select = Handler::new(message);
        self
    }

    /// Sends `message` when the user opens the drawer.
    pub fn on_open(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.on_open = Handler::new(move |()| message.clone());
        self
    }

    /// Sends `message` when the user closes the drawer.
    pub fn on_close(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.on_close = Handler::new(move |()| message.clone());
        self
    }

    fn erase(self) -> Drawer {
        Drawer {
            items: self.items,
            selected: self.selected,
            open: self.open,
            on_select: self.on_select,
            on_open: self.on_open,
            on_close: self.on_close,
            marker: PhantomData,
        }
    }
}

/// A brief message at the bottom of the screen, with an optional action.
///
/// Android shows a Material snackbar. iOS has no such control, so it shows
/// a small banner with the same behaviour. Both dismiss it after a few
/// seconds and report that through `on_dismiss`; the application then stops
/// returning the snackbar.
///
/// It is a setting of a [`Scaffold`], present while the state says so:
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Undo, Dismissed }
/// # let archived = true;
/// let inbox: Widget<Msg> = Scaffold::new()
///     .snackbar(archived.then(|| {
///         Snackbar::new("Message archived")
///             .action("Undo", Msg::Undo)
///             .on_dismiss(Msg::Dismissed)
///     }))
///     .body(Text::new("Inbox"))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::scaffold::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Undo, Dismissed }
/// # let archived = true;
/// let inbox: Widget<Msg> = view! {
///     Scaffold(
///         snackbar: archived.then(|| {
///             Snackbar::new("Message archived")
///                 .action("Undo", Msg::Undo)
///                 .on_dismiss(Msg::Dismissed)
///         }),
///     ) {
///         Text("Inbox")
///     }
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snackbar<M = ()> {
    /// The message.
    pub message: String,
    /// The label of the action button, if there is one.
    pub action: Option<String>,
    /// Tells two snackbars with the same text apart; see [`Snackbar::id`].
    pub id: u64,
    /// What to tell the application when the action is pressed.
    pub on_action: Handler<()>,
    /// What to tell the application when the snackbar goes away by itself or
    /// is swiped away.
    pub on_dismiss: Handler<()>,
    marker: PhantomData<fn() -> M>,
}

impl<M> Snackbar<M> {
    /// Creates a snackbar with a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action: None,
            id: 0,
            on_action: Handler::none(),
            on_dismiss: Handler::none(),
            marker: PhantomData,
        }
    }

    /// Adds an action button that sends `message`.
    pub fn action(mut self, label: impl Into<String>, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.action = Some(label.into());
        self.on_action = Handler::new(move |()| message.clone());
        self
    }

    /// Identifies this snackbar among ones with the same text.
    ///
    /// A snackbar is shown when it differs from the one that is up. Two
    /// with the same message and action are the same snackbar, so "Saved"
    /// returned again while "Saved" is showing does nothing. Give each
    /// occasion its own id (a counter in the state) and the second one is
    /// shown anew, with its full time on screen.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sends `message` when the snackbar times out or is swiped away.
    pub fn on_dismiss(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.on_dismiss = Handler::new(move |()| message.clone());
        self
    }

    fn erase(self) -> Snackbar {
        Snackbar {
            message: self.message,
            action: self.action,
            id: self.id,
            on_action: self.on_action,
            on_dismiss: self.on_dismiss,
            marker: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn menu_items_are_actions_marked_for_the_more_menu() {
        let bar = super::AppBar::new("Notes")
            .action("Refresh", 1)
            .menu_item("Settings", 2)
            .action("Save", 3)
            .menu_item("Help", 4);
        let in_menu: Vec<bool> = bar.actions.iter().map(|action| action.in_menu).collect();
        assert_eq!(in_menu, [false, true, false, true]);
        // One bit per action, in order, so an index means the same action
        // on the bar, in the menu and in the application.
        assert_eq!(super::menu_mask(&bar.actions), 0b1010);
    }

    use super::*;
    use crate::widgets::Text;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Msg {
        Edit,
        Add,
        Tab(usize),
        Go(usize),
        DrawerOpened,
        DrawerClosed,
        Undo,
        SnackbarGone,
    }

    fn erase(scaffold: Scaffold<Msg>) -> (RawWidget, Chrome) {
        split_screen(Widget::from(scaffold).into_raw())
    }

    #[test]
    fn content_alone_is_a_screen_without_chrome() {
        let (body, chrome) = split_screen(Widget::<Msg>::from(Text::new("Hello")).into_raw());
        assert_eq!(body, Widget::<Msg>::from(Text::new("Hello")).into_raw());
        assert_eq!(chrome, Chrome::default());
    }

    #[test]
    fn a_scaffold_is_a_widget_whose_child_is_the_body() {
        let widget: Widget<Msg> = Scaffold::new()
            .app_bar(AppBar::new("Inbox"))
            .child(Text::new("Body"))
            .into();
        assert_eq!(widget.children().len(), 1);
        assert_eq!(
            widget
                .chrome()
                .and_then(|c| c.app_bar.as_ref())
                .map(|b| b.title.as_str()),
            Some("Inbox")
        );
        let (body, chrome) = split_screen(widget.into_raw());
        assert_eq!(body, Widget::<Msg>::from(Text::new("Body")).into_raw());
        assert_eq!(chrome.app_bar.expect("app bar").title, "Inbox");
    }

    #[test]
    fn mapping_a_scaffold_wraps_the_messages_of_its_chrome() {
        #[derive(Debug, PartialEq)]
        enum Parent {
            Child(Msg),
        }
        let widget: Widget<Parent> = Widget::from(
            Scaffold::new()
                .app_bar(AppBar::new("Inbox").action("Edit", Msg::Edit))
                .floating_action_button(Fab::new("Add").on_click(Msg::Add))
                .drawer(Drawer::new([DrawerItem::new("Inbox")]).on_select(Msg::Go)),
        )
        .map(Parent::Child);
        let (_, chrome) = split_screen(widget.into_raw());
        let message = |message: Option<crate::message::Message>| {
            *message
                .expect("handler")
                .downcast::<Parent>()
                .expect("the parent's type")
        };
        let fab = chrome.floating_action_button.expect("fab");
        assert_eq!(message(fab.on_click.message(())), Parent::Child(Msg::Add));
        let app_bar = chrome.app_bar.expect("app bar");
        assert_eq!(
            message(app_bar.actions[0].on_tap.message(())),
            Parent::Child(Msg::Edit)
        );
        let drawer = chrome.drawer.expect("drawer");
        assert_eq!(
            message(drawer.on_select.message(2)),
            Parent::Child(Msg::Go(2))
        );
    }

    #[test]
    fn every_slot_keeps_its_configuration_and_messages() {
        let scaffold = Scaffold::new()
            .app_bar(
                AppBar::new("Inbox")
                    .subtitle("12 new")
                    .back_title("Back")
                    .action("Edit", Msg::Edit),
            )
            .body(Text::new("Body"))
            .bottom_navigation(
                BottomNavigation::new([BottomNavItem::new("Home", Icon::new())])
                    .on_select(Msg::Tab),
            )
            .floating_action_button(
                Fab::new("Add")
                    .icon(Icon::new().sf("plus"))
                    .on_click(Msg::Add),
            )
            .drawer(
                Drawer::new([DrawerItem::new("Inbox"), DrawerItem::new("Archive")])
                    .selected(1)
                    .open(true)
                    .on_select(Msg::Go)
                    .on_open(Msg::DrawerOpened)
                    .on_close(Msg::DrawerClosed),
            )
            .snackbar(
                Snackbar::new("Deleted")
                    .action("Undo", Msg::Undo)
                    .on_dismiss(Msg::SnackbarGone),
            );
        let (_, chrome) = erase(scaffold);

        let message = |message: Option<crate::message::Message>| {
            *message
                .expect("handler")
                .downcast::<Msg>()
                .expect("the application's message type")
        };
        let app_bar = chrome.app_bar.expect("app bar");
        assert_eq!(app_bar.title, "Inbox");
        assert_eq!(app_bar.subtitle.as_deref(), Some("12 new"));
        assert_eq!(message(app_bar.actions[0].on_tap.message(())), Msg::Edit);
        let bar = chrome.bottom_navigation.expect("bottom navigation");
        assert_eq!(message(bar.on_select.message(0)), Msg::Tab(0));
        let fab = chrome.floating_action_button.expect("fab");
        assert_eq!(fab.icon.ios_name(), Some("plus"));
        assert_eq!(message(fab.on_click.message(())), Msg::Add);
        let drawer = chrome.drawer.expect("drawer");
        assert!(drawer.open);
        assert_eq!(drawer.selected, Some(1));
        assert_eq!(message(drawer.on_select.message(1)), Msg::Go(1));
        assert_eq!(message(drawer.on_open.message(())), Msg::DrawerOpened);
        assert_eq!(message(drawer.on_close.message(())), Msg::DrawerClosed);
        let snackbar = chrome.snackbar.expect("snackbar");
        assert_eq!(snackbar.action.as_deref(), Some("Undo"));
        assert_eq!(message(snackbar.on_action.message(())), Msg::Undo);
        assert_eq!(message(snackbar.on_dismiss.message(())), Msg::SnackbarGone);
    }

    #[test]
    fn a_slot_accepts_an_option_so_state_can_decide() {
        let none: Option<Snackbar<Msg>> = None;
        let (_, chrome) = erase(Scaffold::<Msg>::new().snackbar(none));
        assert!(chrome.snackbar.is_none());
    }
}
