//! Image: bundled assets, SVGs, remote images, every way an image can fill
//! its frame, sizing, and icons. It has no state.

use krabik_ui_dsl::ui::{
    Align, Column, Icon, Image, ImageScale, ImageSource, Row, Text, Widget, Wrap,
};

use crate::common::{
    COLOR_ACCENT, COLOR_BLUE, COLOR_BORDER, COLOR_PURPLE, COLOR_SURFACE, body, caption, heading,
    page,
};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
    page(
        "Image",
        "Bundled assets load immediately; remote images load from a URL.",
        body![
            Image::new(ImageSource::asset("krabik.webp"))
                .width(96)
                .height(96)
                .corner_radius(18)
                .accessibility_label("Krabik app icon"),
            caption("Bundled asset, 96×96 with rounded corners."),
            Image::new(ImageSource::asset("krabik.webp"))
                .width(72)
                .corner_radius(12)
                .accessibility_label("Intrinsic asset icon"),
            caption("Bundled asset sized from its intrinsic aspect ratio."),
            Image::new(ImageSource::asset("sunrise.svg"))
                .width(240)
                .corner_radius(12)
                .accessibility_label("Vector sunrise"),
            caption(
                "An SVG asset, drawn in Rust at the size it is shown. The sun's glow is an SVG blur filter."
            ),
            Image::new(ImageSource::url("https://picsum.photos/600/300"))
                .width_percent(1.0)
                .aspect_ratio(2.0)
                .corner_radius(16)
                .scale(ImageScale::Fill)
                .accessibility_label("Remote landscape photo"),
            caption("Remote image, 2:1 aspect ratio cropped to fill."),
            heading::<M>("How an image fills its frame"),
            caption(
                "The same picture in every ImageScale, in a 140×84 frame. Every mode centres the image."
            ),
            Text::new("A picture larger than the frame").bold(),
            caption("An SVG of 320×180 points: Center crops it, ScaleDown fits it like Fit."),
            image_scales("Large", ImageSource::asset("sunrise.svg")),
            Text::new("A picture smaller than the frame").bold(),
            caption(
                "An SVG of 64×40 points: Fit and Fill enlarge it, Center and ScaleDown keep its size."
            ),
            image_scales("Small", ImageSource::asset("ticket.svg")),
            Text::new("A bitmap").bold(),
            caption(
                "A 192-pixel square WebP, placed by the platform's own image view. Android counts its pixels at the screen's density, iOS as points, so it is smaller on Android."
            ),
            image_scales("Bitmap", ImageSource::asset("krabik.webp")),
            Text::new("A remote image").bold(),
            caption(
                "Loaded from a URL (600×300). A remote image has no size until it loads, so the frame gives it one."
            ),
            image_scales(
                "Remote",
                ImageSource::url("https://picsum.photos/seed/krabik/600/300")
            ),
            heading::<M>("Sizing"),
            caption("The 320×180 sunrise and the 64×40 ticket, each outlined at the size it gets."),
            Wrap::new()
                .spacing(12)
                .run_spacing(12)
                .width_percent(1.0)
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg")).width(120),
                    "Sized width",
                    "Width 120: height follows",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg")).height(48),
                    "Sized height",
                    "Height 48: width follows",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(84)
                        .aspect_ratio(1.0),
                    "Sized square",
                    "Square frame: Fit letterboxes",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("ticket.svg")),
                    "Sized natural",
                    "No size: its natural 64×40",
                )),
            sized_image(
                Image::new(ImageSource::asset("sunrise.svg")).width_percent(0.5),
                "Sized half",
                "Half the width: height follows",
            ),
            heading::<M>("Other options"),
            Row::new()
                .spacing(12)
                .align_items(Align::Center)
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .aspect_ratio(1.0)
                        .scale(ImageScale::Fill)
                        .corner_radius(48)
                        .accessibility_label("Round sunrise"),
                )
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .height(64)
                        .scale(ImageScale::Fill)
                        .corner_radius(8)
                        .border(3, COLOR_ACCENT)
                        .accessibility_label("Bordered sunrise"),
                )
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .opacity(0.4)
                        .accessibility_label("Faded sunrise"),
                ),
            caption("Fill with corners as large as the image makes a circle; a border; opacity."),
            heading::<M>("Icons"),
            Row::new()
                .spacing(16)
                .align_items(Align::Center)
                .child(Image::icon(Icon::search()))
                .child(Image::icon(Icon::search()).size(36))
                .child(Image::icon(Icon::search()).tint(COLOR_ACCENT))
                .child(Image::icon(Icon::check()).tint(COLOR_BLUE).size(36)),
            caption("An icon is 24 points and the text color unless size and tint say otherwise."),
            {
                let mut row = Wrap::new().spacing(16).run_spacing(12).width_percent(1.0);
                for icon in [
                    Icon::add(),
                    Icon::remove(),
                    Icon::close(),
                    Icon::check(),
                    Icon::search(),
                    Icon::chevron_down(),
                    Icon::chevron_up(),
                    Icon::chevron_right(),
                    Icon::more(),
                ] {
                    row = row.child(Image::icon(icon));
                }
                row
            },
            caption("Built-in icons, the same on both platforms."),
            Row::new()
                .spacing(16)
                .align_items(Align::Center)
                .child(
                    Image::icon(Icon::new().drawable("ic_home").sf("house.fill"))
                        .tint(COLOR_BLUE)
                        .accessibility_label("Icon home"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_settings").sf("gearshape.fill"))
                        .accessibility_label("Icon settings"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_save").sf("square.and.arrow.down"))
                        .tint(COLOR_ACCENT)
                        .accessibility_label("Icon save"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_refresh").sf("arrow.clockwise"))
                        .size(32)
                        .tint(COLOR_PURPLE)
                        .accessibility_label("Icon refresh"),
                ),
            caption("By name: an Android drawable resource, an SF Symbol on iOS."),
            Image::icon(Icon::new().shared("no-such-icon"))
                .size(36)
                .background(COLOR_SURFACE)
                .border(1, COLOR_BORDER)
                .accessibility_label("Icon missing"),
            caption("A name the platform does not have shows nothing."),
        ],
    )
}

/// Every way an image can fill its frame, each with its name.
const IMAGE_SCALES: [(ImageScale, &str); 5] = [
    (ImageScale::Fit, "Fit"),
    (ImageScale::Fill, "Fill"),
    (ImageScale::Stretch, "Stretch"),
    (ImageScale::Center, "Center"),
    (ImageScale::ScaleDown, "ScaleDown"),
];

/// One picture in every `ImageScale`, each in the same outlined frame, so
/// the frame shows where the image ends.
fn image_scales<M: 'static>(name: &str, source: ImageSource) -> Widget<M> {
    let mut tiles = Wrap::new().spacing(12).run_spacing(12).width_percent(1.0);
    for (scale, label) in IMAGE_SCALES {
        tiles = tiles.child(
            Column::new()
                .spacing(4)
                .align_items(Align::Start)
                .child(
                    Image::new(source.clone())
                        .scale(scale)
                        .width(140)
                        .height(84)
                        .background(COLOR_SURFACE)
                        .border(1, COLOR_BORDER)
                        .accessibility_label(format!("{name} {label}")),
                )
                .child(caption(label)),
        );
    }
    tiles.into()
}

/// An image outlined so its frame shows, above a caption.
fn sized_image<M: 'static>(image: Image<M>, label: &str, note: &str) -> Widget<M> {
    Column::new()
        .spacing(4)
        .align_items(Align::Start)
        .child(
            image
                .background(COLOR_SURFACE)
                .border(1, COLOR_BORDER)
                .accessibility_label(label),
        )
        .child(caption(note))
        .into()
}
