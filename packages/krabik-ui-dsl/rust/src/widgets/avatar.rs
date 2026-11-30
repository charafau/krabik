//! The `avatar` widget: a round picture or a pair of initials.

use std::marker::PhantomData;

use crate::style::{Align, Color, IntoPoints, Justify, Length};
use crate::widget::{RawWidget, Widget, WidgetKind, finish, style_builder};
use crate::widgets::{Container, Image, ImageScale, ImageSource, Text};

/// A circle that shows a person: their picture, or their initials on a
/// color. For the leading side of a [`ListTile`](crate::ui::ListTile), a
/// profile header, a list of participants.
///
/// It has no native view of its own. A picture avatar is an
/// [`Image`](crate::ui::Image) clipped to the circle: an `ImageView` on
/// Android, a `UIImageView` on iOS. An initials avatar is a
/// [`Container`](crate::ui::Container) holding a bold
/// [`Text`](crate::ui::Text) at 0.4 times the diameter: a `FrameLayout` with a
/// `TextView`, a `UIView` with a `UILabel`.
///
/// It is 40 points across unless [`radius`](Self::radius) says otherwise.
/// The circle's background is [`Color::OUTLINE`](crate::ui::Color::OUTLINE).
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # struct User { photo: String }
/// # let user = User { photo: "https://example.com/me.png".into() };
/// let photo: Widget = Avatar::image(ImageSource::url(&user.photo)).into();
/// let small: Widget = Avatar::initials("RW").radius(16).into();
/// ```
///
/// The same with [`view!`](crate::view):
///
/// ```rust
/// # use krabik_ui_dsl::ui::*;
/// # use krabik_ui_dsl::view;
/// # struct User { photo: String }
/// # let user = User { photo: "https://example.com/me.png".into() };
/// let photo: Widget = view! { Avatar::image(ImageSource::url(&user.photo)) };
/// let small: Widget = view! { Avatar::initials("RW", radius: 16) };
/// ```
pub struct Avatar<M = ()>(
    pub(crate) RawWidget,
    pub(crate) PhantomData<fn() -> M>,
    Parts,
);

enum Parts {
    Image(ImageSource),
    Initials { text: String, color: Color },
}

impl<M> Avatar<M> {
    fn with(parts: Parts) -> Self {
        let mut shell = RawWidget::container(WidgetKind::Column);
        shell.style.background = Some(Color::OUTLINE);
        shell.style.align_items = Align::Center;
        shell.style.justify_content = Justify::Center;
        Self(shell, PhantomData, parts).radius(20)
    }

    /// Creates an avatar that shows a picture, cropped to the circle.
    pub fn image(source: ImageSource) -> Self {
        Self::with(Parts::Image(source))
    }

    /// Creates an avatar that shows a short text, usually two letters.
    pub fn initials(text: impl Into<String>) -> Self {
        Self::with(Parts::Initials {
            text: text.into(),
            color: Color::TEXT,
        })
    }

    /// Sets the radius of the circle; the avatar is twice as wide.
    pub fn radius(mut self, radius: impl IntoPoints) -> Self {
        let radius = radius.into_points();
        self.0.style.width = Length::Points(radius * 2.0);
        self.0.style.height = Length::Points(radius * 2.0);
        self.0.style.corner_radius = radius;
        self
    }

    /// Sets the color of the initials.
    pub fn color(mut self, value: impl Into<Color>) -> Self {
        if let Parts::Initials { color, .. } = &mut self.2 {
            *color = value.into();
        }
        self
    }
}

impl<M: 'static> From<Avatar<M>> for Widget<M> {
    fn from(component: Avatar<M>) -> Self {
        let Avatar(shell, _, parts) = component;
        match parts {
            // The image is the circle: a view clips its own content to its
            // rounded corners.
            Parts::Image(source) => finish(shell, Image::new(source).scale(ImageScale::Fill)),
            Parts::Initials { text, color } => {
                let diameter = match shell.style.width {
                    Length::Points(diameter) => diameter,
                    _ => 40.0,
                };
                finish(
                    shell,
                    Container::new()
                        .child(Text::new(text).size(diameter * 0.4).color(color).bold()),
                )
            }
        }
    }
}

style_builder!(Avatar);
