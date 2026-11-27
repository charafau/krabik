//! Windowed list: only the rows inside the window exist as native widgets.

use std::sync::Arc;

use krabik_ui_dsl::ui::{Align, Column, EdgeInsets, List, Row, Text, Widget};

use crate::common::{COLOR_SURFACE, COLOR_TEXT, caption};

// State

/// The rows. They are shared, so a render does not copy 200 strings.
#[derive(Debug)]
pub struct ListState {
    items: Arc<Vec<String>>,
}

impl Default for ListState {
    fn default() -> Self {
        Self {
            items: Arc::new(
                (1..=200)
                    .map(|index| format!("Windowed row {index}"))
                    .collect(),
            ),
        }
    }
}

// View

/// The list is not in a scroll view: it scrolls by itself and fills the
/// screen. It sends no messages.
pub fn view<M: 'static>(state: &ListState) -> Widget<M> {
    let items = state.items.clone();
    let mut column = Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Windowed list").size(28).bold().color(COLOR_TEXT))
        .child(caption(
            "Only the rows inside the window exist as native widgets.",
        ))
        .child(
            List::new(items)
                .item_height(44)
                .buffer(3)
                .key(|row| row.clone())
                .row(|row| {
                    Row::new()
                        .width_percent(1.0)
                        .padding_each(EdgeInsets::symmetric(12, 8))
                        .background(COLOR_SURFACE)
                        .corner_radius(8)
                        .child(Text::new(row.clone()).size(15))
                        .into()
                }),
        );
    column = column.child(caption("Scroll to keep discovering rows."));
    column.into()
}
