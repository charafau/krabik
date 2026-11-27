//! Layouts: rows, columns and spacers compose with flexbox. It has no state.

use krabik_ui_dsl::ui::{Color, EdgeInsets, Justify, Row, Spacer, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_AMBER, COLOR_BLUE, COLOR_PURPLE, body, caption, page};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
    page(
        "Layouts",
        "Rows, columns and spacers compose with flexbox.",
        body![
            caption("A spacer pushes its siblings to the edges."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .child(chip("Start", COLOR_BLUE))
                .child(Spacer::new())
                .child(chip("End", COLOR_ACCENT)),
            caption("A fixed width next to a growing one."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .child(chip("120dp", COLOR_BLUE).width(120))
                .child(chip("grow", COLOR_ACCENT).grow(1.0)),
            caption("Distribution: space between."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .justify_content(Justify::SpaceBetween)
                .child(chip("A", COLOR_BLUE))
                .child(chip("B", COLOR_AMBER))
                .child(chip("C", COLOR_PURPLE)),
        ],
    )
}

/// A small coloured label.
fn chip<M>(text: &str, color: Color) -> Text<M> {
    Text::new(text)
        .size(14)
        .color(0xFFFF_FFFF)
        .background(color)
        .padding_each(EdgeInsets::symmetric(10, 4))
        .corner_radius(6)
}
