//! The `chip` widget: a compact, rounded label that can be picked or removed.

use std::marker::PhantomData;

use crate::message::Handler;
use crate::style::{Align, Color, EdgeInsets, Icon, Justify, Length};
use crate::widget::{RawWidget, Widget, WidgetKind, finish, style_builder};
use crate::widgets::{Container, Image, Row, Text};

/// The background of a selected chip. The default theme makes it the
/// accent, mostly transparent.
const SELECTED: Color = Color::SECONDARY_CONTAINER;

/// A compact, rounded label: a filter that can be switched on, a tag that
/// can be removed, a suggestion that can be tapped.
///
/// It has no native view of its own: it is a tappable
/// [`Container`](crate::ui::Container) around a [`Row`](crate::ui::Row) of an
/// optional icon, a [`Text`](crate::ui::Text) and an optional remove button.
/// On Android that is a `FrameLayout` with an `ImageView` and a `TextView`; on
/// iOS a `UIView` with a tap gesture, a `UIImageView` and a `UILabel`.
///
/// It is 32 points tall, with 12 points of padding at each side, and as wide
/// as its content.
///
/// A selected chip is filled with a light accent and shows a check mark in
/// place of its icon; an unselected one has an outline. Setting a
/// `background` or a `border` replaces both looks. The state is the
/// application's: `on_tap` only reports the tap. Several chips in a
/// [`Wrap`](crate::ui::Wrap) are how a choice of many is offered.
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { ToggleRust, RemoveTag(usize) }
/// # let rust = true;
/// let chips: Widget<Msg> = Wrap::new()
///     .spacing(8)
///     .run_spacing(8)
///     .child(Chip::new("Rust").selected(rust).on_tap(Msg::ToggleRust))
///     .child(Chip::new("draft").on_delete(Msg::RemoveTag(3)))
///     .into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # #[derive(Clone, Debug, PartialEq)] enum Msg { ToggleRust, RemoveTag(usize) }
/// # let rust = true;
/// let chips: Widget<Msg> = view! {
///     Wrap(spacing: 8, run_spacing: 8) {
///         Chip("Rust", selected: rust, on_tap: Msg::ToggleRust)
///         Chip("draft", on_delete: Msg::RemoveTag(3))
///     }
/// };
/// ```
pub struct Chip<M = ()>(
    pub(crate) RawWidget,
    pub(crate) PhantomData<fn() -> M>,
    Parts,
);

struct Parts {
    label: String,
    icon: Option<Icon>,
    selected: bool,
    on_tap: Handler<()>,
    on_delete: Handler<()>,
}

impl<M> Chip<M> {
    /// Creates a chip with the given label.
    pub fn new(label: impl Into<String>) -> Self {
        let mut shell = RawWidget::container(WidgetKind::Column);
        shell.style.height = Length::Points(32.0);
        shell.style.corner_radius = 16.0;
        shell.style.padding = EdgeInsets::symmetric(12.0, 0.0);
        shell.style.justify_content = Justify::Center;
        Self(
            shell,
            PhantomData,
            Parts {
                label: label.into(),
                icon: None,
                selected: false,
                on_tap: Handler::none(),
                on_delete: Handler::none(),
            },
        )
    }

    /// Shows an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.2.icon = Some(icon);
        self
    }

    /// Shows the chip as picked.
    pub fn selected(mut self, selected: bool) -> Self {
        self.2.selected = selected;
        self
    }
}

impl<M: Clone + Send + Sync + 'static> Chip<M> {
    /// Sends `message` when the chip is tapped.
    pub fn on_tap(mut self, message: M) -> Self {
        self.2.on_tap = Handler::new(move |()| message.clone());
        self
    }

    /// Shows a remove button after the label that sends `message`.
    pub fn on_delete(mut self, message: M) -> Self {
        self.2.on_delete = Handler::new(move |()| message.clone());
        self
    }
}

impl<M: 'static> From<Chip<M>> for Widget<M> {
    fn from(component: Chip<M>) -> Self {
        let Chip(mut shell, _, parts) = component;
        // The look follows the state unless the application styled the chip.
        if shell.style.background.is_none() && shell.style.border.is_none() {
            if parts.selected {
                shell.style.background = Some(SELECTED);
            } else {
                shell.style.border = Some(crate::style::Border::new(1.0, Color::OUTLINE));
            }
        }
        let mut row = Row::<M>::new().spacing(6).align_items(Align::Center);
        if parts.selected {
            row = row.child(Image::icon(Icon::check()).size(16).key("check"));
        } else if let Some(icon) = parts.icon {
            row = row.child(Image::icon(icon).size(16).key("icon"));
        }
        row = row.child(Text::new(parts.label.clone()).size(14).key("label"));
        if parts.on_delete.is_set() {
            row = row.child(
                Container::new()
                    .handler(parts.on_delete)
                    .accessibility_label(format!("Remove {}", parts.label))
                    .key("delete")
                    .child(Image::icon(Icon::close()).size(16)),
            );
        }
        finish(shell, Container::new().handler(parts.on_tap).child(row))
    }
}

style_builder!(Chip);
