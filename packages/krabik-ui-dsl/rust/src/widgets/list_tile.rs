//! The `list_tile` widget: one row of a list or a settings screen.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::style::{Align, Color, EdgeInsets, Justify};
use crate::widget::{RawWidget, Widget, WidgetKind, finish, style_builder};
use crate::widgets::{Column, Container, Row, Text};

/// A row with a title, an optional second line, and room for something
/// before and after: an icon, an avatar, a switch. For the rows of a list or
/// a settings screen.
///
/// It has no native view of its own: it is a tappable
/// [`Container`](crate::ui::Container) around a [`Row`](crate::ui::Row) of the
/// leading widget, a [`Column`](crate::ui::Column) of one or two
/// [`Text`](crate::ui::Text)s, and the trailing widget. On Android that is a
/// `FrameLayout`; on iOS a `UIView` with a tap gesture.
///
/// It is at least 56 points tall, with 16 points of padding at each side and
/// 8 above and below. The texts take the width the leading and trailing
/// widgets leave. A control in `leading` or `trailing` keeps its own taps.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Wifi(bool), OpenWifi }
/// # let wifi = true;
/// let tile: Widget<Msg> = ListTile::new("Wi-Fi")
///     .subtitle("Home network")
///     .leading(Image::icon(Icon::new().drawable("ic_wifi").sf("wifi")))
///     .trailing(Switch::new(wifi).on_toggle(Msg::Wifi))
///     .on_tap(Msg::OpenWifi)
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { Wifi(bool), OpenWifi }
/// # let wifi = true;
/// let tile: Widget<Msg> = view! {
///     ListTile(
///         "Wi-Fi",
///         subtitle: "Home network",
///         leading: Image::icon(Icon::new().drawable("ic_wifi").sf("wifi")),
///         trailing: Switch::new(wifi).on_toggle(Msg::Wifi),
///         on_tap: Msg::OpenWifi,
///     )
/// };
/// ```
pub struct ListTile<M = ()>(
    pub(crate) RawWidget,
    pub(crate) PhantomData<fn() -> M>,
    Parts,
);

struct Parts {
    title: String,
    subtitle: Option<String>,
    leading: Option<RawWidget>,
    trailing: Option<RawWidget>,
    on_tap: Handler<()>,
}

impl<M> ListTile<M> {
    /// Creates a tile with the given title.
    pub fn new(title: impl Into<String>) -> Self {
        let mut shell = RawWidget::container(WidgetKind::Column);
        shell.style.padding = EdgeInsets::symmetric(16.0, 8.0);
        shell.style.min_height = Some(56.0);
        shell.style.justify_content = Justify::Center;
        Self(
            shell,
            PhantomData,
            Parts {
                title: title.into(),
                subtitle: None,
                leading: None,
                trailing: None,
                on_tap: Handler::none(),
            },
        )
    }

    /// Adds a second, quieter line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.2.subtitle = Some(subtitle.into());
        self
    }

    /// Puts a widget before the title.
    pub fn leading(mut self, element: impl Into<Widget<M>>) -> Self {
        self.2.leading = Some(element.into().into_raw());
        self
    }

    /// Puts a widget after the title, at the end of the row.
    pub fn trailing(mut self, element: impl Into<Widget<M>>) -> Self {
        self.2.trailing = Some(element.into().into_raw());
        self
    }

    /// Sends `message` when the tile is tapped.
    pub fn on_tap(mut self, message: M) -> Self
    where
        M: Clone + Send + Sync + 'static,
    {
        self.2.on_tap = Handler::new(move |()| message.clone());
        self
    }
}

impl<M: 'static> From<ListTile<M>> for Widget<M> {
    fn from(component: ListTile<M>) -> Self {
        let ListTile(shell, _, parts) = component;
        let mut texts = Column::<M>::new()
            .spacing(2)
            .grow(1)
            .child(Text::new(parts.title));
        if let Some(subtitle) = parts.subtitle {
            texts = texts.child(
                Text::new(subtitle)
                    .style(crate::typography::TextRole::BodyMedium)
                    .color(Color::SECONDARY_TEXT),
            );
        }
        let mut row = Row::<M>::new().spacing(16).align_items(Align::Center);
        if let Some(leading) = parts.leading {
            row = row.child(Widget::from_raw(leading));
        }
        row = row.child(texts);
        if let Some(trailing) = parts.trailing {
            row = row.child(Widget::from_raw(trailing));
        }
        finish(shell, Container::new().handler(parts.on_tap).child(row))
    }
}

style_builder!(ListTile);
