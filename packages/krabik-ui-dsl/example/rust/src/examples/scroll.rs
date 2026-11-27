//! Scroll view: vertical and horizontal containers clip their content and
//! scroll natively. It has no state.

use krabik_ui_dsl::ui::{Align, Color, Column, EdgeInsets, Row, ScrollView, Text, Widget};

use crate::common::{
    COLOR_ACCENT, COLOR_AMBER, COLOR_BLUE, COLOR_PURPLE, COLOR_SURFACE, body, caption, page,
};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
    let mut vertical = Column::new().spacing(8).width_percent(1.0);
    for index in 1..=20 {
        vertical = vertical.child(
            Row::new()
                .width_percent(1.0)
                .padding_each(EdgeInsets::symmetric(12, 10))
                .background(if index % 2 == 0 {
                    COLOR_SURFACE
                } else {
                    Color::BACKGROUND
                })
                .corner_radius(8)
                .child(Text::new(format!("Row {index}")).size(15)),
        );
    }

    let mut strip = ScrollView::horizontal()
        .width_percent(1.0)
        .height(52)
        .align_items(Align::Center);
    for (label, color) in [
        ("One", COLOR_BLUE),
        ("Two", COLOR_ACCENT),
        ("Three", COLOR_AMBER),
        ("Four", COLOR_PURPLE),
        ("Five", COLOR_BLUE),
        ("Six", COLOR_ACCENT),
        ("Seven", COLOR_AMBER),
        ("Eight", COLOR_PURPLE),
    ] {
        strip = strip.child(
            Text::new(label)
                .size(14)
                .color(0xFFFF_FFFF)
                .background(color)
                .padding_each(EdgeInsets::symmetric(10, 4))
                .margin_each(EdgeInsets::symmetric(4, 0)),
        );
    }

    page(
        "Scroll view",
        "Vertical and horizontal containers clip their content and scroll natively.",
        body![
            ScrollView::new()
                .width_percent(1.0)
                .height(220)
                .child(vertical),
            caption("Vertical scroll view, 20 rows."),
            strip,
            caption("Horizontal scroll view, eight chips."),
        ],
    )
}
