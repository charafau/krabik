//! The `image` widget: properties and builder.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::style::{Color, Icon, IntoPoints, Length};
use crate::widgets::IntrinsicSize;

/// Where an image is loaded from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageSource {
    /// A file bundled in the platform application's assets.
    Asset(String),
    /// A remote image URL.
    Url(String),
    /// An icon the platform has by name: an Android drawable resource, an
    /// SF Symbol or an image of the iOS asset catalog.
    Icon(Icon),
}

impl ImageSource {
    /// An image bundled with the application.
    pub fn asset(path: impl Into<String>) -> Self {
        Self::Asset(path.into())
    }

    /// An image loaded from a URL.
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(url.into())
    }
}

/// How an image fills its frame. Every mode centres the image.
///
/// | Mode | Android `ScaleType` | iOS `contentMode` |
/// |---|---|---|
/// | `Fit` | `FIT_CENTER` | `scaleAspectFit` |
/// | `Fill` | `CENTER_CROP` | `scaleAspectFill` |
/// | `Stretch` | `FIT_XY` | `scaleToFill` |
/// | `Center` | `CENTER` | `center` |
/// | `ScaleDown` | `CENTER_INSIDE` | `center` or `scaleAspectFit`, whichever applies |
///
/// An SVG asset is drawn by Rust in the same way, on both platforms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageScale {
    /// Scale the image to fit inside the frame, preserving its aspect ratio.
    /// A small image is enlarged; empty bands may show on two sides.
    #[default]
    Fit,
    /// Scale the image to fill the frame, preserving its aspect ratio and
    /// cropping the excess.
    Fill,
    /// Scale each side to the frame's, so the image fills it exactly and
    /// loses its aspect ratio.
    Stretch,
    /// Show the image at its natural size, cropped if it is larger than the
    /// frame.
    Center,
    /// Like `Fit`, but never enlarge: an image smaller than the frame stays at
    /// its natural size.
    ScaleDown,
}

impl ImageScale {
    /// The number this mode crosses to Kotlin as; `KrabikImages` reads it.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) const fn code(self) -> i32 {
        match self {
            Self::Fit => 0,
            Self::Fill => 1,
            Self::Stretch => 2,
            Self::Center => 3,
            Self::ScaleDown => 4,
        }
    }

    /// The mode a number from [`ImageScale::code`] stands for; `Fit` for any
    /// other number.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Fill,
            2 => Self::Stretch,
            3 => Self::Center,
            4 => Self::ScaleDown,
            _ => Self::Fit,
        }
    }

    /// Whether the image can reach past its frame, so the frame must clip it.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(crate) const fn overflows(self) -> bool {
        matches!(self, Self::Fill | Self::Center)
    }
}

/// Platform-independent properties of an image node.
#[derive(Clone, Debug, PartialEq, Widget)]
#[widget(
    name = Image,
    about = "A picture: a file bundled with the app, an image from a URL, or an icon.\n\nOn Android it is an `ImageView`; bundled files come from the app's `assets` folder and URLs are loaded with Coil. On iOS it is a `UIImageView`; bundled files are files at the root of the app bundle and URLs are loaded with `NSURLSession`. An `.svg` asset is drawn in Rust at the size it is shown, on both platforms, when the crate's `svg` feature is on. [`Image::icon`] shows an icon the platform has by name.\n\nA bundled image is as large as its natural size, scaled down to the width it is given; with only a width or only a height set, the other side follows the image's aspect ratio. An icon is 24 points square. A remote image has no size until it is given one, so give it a width and a height, or a width and an [`aspect_ratio`](Self::aspect_ratio).\n\n```rust\n# use krabik_ui_dsl::ui::*;\nlet logo: Widget = Image::new(ImageSource::asset(\"logo.webp\"))\n    .width(96)\n    .accessibility_label(\"Logo\")\n    .into();\nlet photo: Widget = Image::new(ImageSource::url(\"https://example.com/photo.jpg\"))\n    .width_percent(1.0)\n    .aspect_ratio(2.0)\n    .scale(ImageScale::Fill)\n    .corner_radius(16)\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\nlet logo: Widget = view! {\n    Image(ImageSource::asset(\"logo.webp\"), width: 96, accessibility_label: \"Logo\")\n};\nlet photo: Widget = view! {\n    Image(\n        ImageSource::url(\"https://example.com/photo.jpg\"),\n        .fill_width,\n        aspect_ratio: 2.0,\n        scale: ImageScale::Fill,\n        corner_radius: 16,\n    )\n};\n```",
    new = "Creates an image with the given source.\n\nGive the image an explicit width and height, or let a parent stretch it; intrinsic sizing is not available for remote images yet."
)]
pub struct ImageProps {
    /// The source of the image.
    #[widget(arg)]
    pub source: ImageSource,
    /// How the image fills its frame.
    #[widget(set)]
    pub scale: ImageScale,
    /// The one color an icon is drawn in. Other images ignore it.
    #[widget(set(some, into))]
    pub tint: Option<Color>,
}

/// The side of an icon that was given no size, in logical points.
pub(crate) const ICON_SIZE: f32 = 24.0;

impl<M> Image<M> {
    /// Creates an icon: a small image the platform has by name, drawn in one
    /// color.
    ///
    /// ```rust
    /// # use krabik_ui_dsl::ui::*;
    /// let add: Widget = Image::icon(Icon::new().drawable("ic_add").sf("plus"))
    ///     .size(20)
    ///     .tint(Color::ACCENT)
    ///     .into();
    /// let search: Widget = Image::icon(Icon::search())
    ///     .accessibility_label("Search")
    ///     .into();
    /// ```
    ///
    /// It is 24 points square and in the text color unless
    /// [`size`](Self::size) and [`tint`](Self::tint) say otherwise. A name
    /// the platform does not have shows nothing. An icon that stands alone
    /// should say what it means with `.accessibility_label(..)`.
    pub fn icon(icon: Icon) -> Self {
        Self::new(ImageSource::Icon(icon)).tint(Color::TEXT)
    }

    /// Sets the width and the height to the same value.
    pub fn size(mut self, value: impl IntoPoints) -> Self {
        let value = Length::Points(value.into_points());
        self.0.style.width = value;
        self.0.style.height = value;
        self
    }
}

impl IntrinsicSize for ImageProps {
    /// The image's natural size, or zero while it is unknown (for example a
    /// remote image that has not loaded). The layout scales it to the
    /// node's style.
    fn intrinsic_size(&self, _max_width: Option<f32>, measurer: &dyn Measure) -> Size {
        if matches!(self.source, ImageSource::Icon(_)) {
            return Size::new(ICON_SIZE, ICON_SIZE);
        }
        match measurer.image_size(self) {
            Some(natural) if natural.width > 0.0 && natural.height > 0.0 => natural,
            _ => Size::ZERO,
        }
    }
}
