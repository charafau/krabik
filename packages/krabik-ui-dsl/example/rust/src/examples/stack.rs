//! Stack: children lie on top of each other, the first at the back. It
//! has no state.

use krabik_ui_dsl::ui::{
    Align, Color, Column, Image, ImageScale, ImageSource, Spacer, Stack, Text, Widget,
};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, body, caption, page};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
    const WHITE: Color = Color::fixed(0xFFFF_FFFF);
    page(
        "Stack",
        "Children lie on top of each other, the first at the back.",
        body![
            // Every child fills the stack: an image, and over it a column
            // that pushes its caption to the bottom.
            Stack::new()
                .width_percent(1.0)
                .height(180)
                .corner_radius(16)
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .scale(ImageScale::Fill)
                        .accessibility_label("Sunrise backdrop"),
                )
                .child(
                    Column::new().padding(14).child(Spacer::new()).child(
                        Text::new("Caption over the art")
                            .size(18)
                            .bold()
                            .color(WHITE)
                    ),
                ),
            caption("An SVG fills the stack; the caption is the stack's second child."),
            // With an alignment the children keep their own size.
            Stack::new()
                .width_percent(1.0)
                .height(120)
                .background(COLOR_SURFACE)
                .corner_radius(16)
                .align_items(Align::Center)
                .child(
                    Spacer::new()
                        .width(96)
                        .height(96)
                        .background(COLOR_ACCENT)
                        .corner_radius(48),
                )
                .child(Text::new("Centered").size(16).bold().color(WHITE)),
            caption("align_items(Center) places both children in the middle."),
        ],
    )
}
