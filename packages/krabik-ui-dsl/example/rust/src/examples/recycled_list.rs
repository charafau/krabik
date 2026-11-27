//! Recycled list: a native recycler builds and reuses rows on demand.

use std::sync::Arc;

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Align, Button, Column, EdgeInsets, List, Row, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, COLOR_TEXT, caption};

// State

#[derive(Debug)]
pub struct RecycledListState {
    items: Arc<Vec<String>>,
    taps: usize,
    /// Whether every row shows its "updated" label.
    updated: bool,
}

impl Default for RecycledListState {
    fn default() -> Self {
        Self {
            items: Arc::new(
                (1..=1000)
                    .map(|index| format!("Recycled row {index}"))
                    .collect(),
            ),
            taps: 0,
            updated: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecycledListMsg {
    Tap,
    Shuffle,
}

impl RecycledListState {
    pub fn update(&mut self, msg: RecycledListMsg) -> Command<RecycledListMsg> {
        match msg {
            RecycledListMsg::Tap => self.taps += 1,
            RecycledListMsg::Shuffle => self.updated = !self.updated,
        }
        Command::none()
    }
}

// View

pub fn view(state: &RecycledListState) -> Widget<RecycledListMsg> {
    let items = state.items.clone();
    let alt = state.updated;
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Recycled list").size(28).bold().color(COLOR_TEXT))
        .child(caption(
            "A native recycler builds and reuses rows on demand.",
        ))
        .child(
            Row::new()
                .width_percent(1.0)
                .spacing(12)
                .align_items(Align::Center)
                .child(
                    Text::new(format!("Row taps: {}", state.taps))
                        .size(16)
                        .color(COLOR_ACCENT)
                        .grow(1.0),
                )
                .child(
                    Button::new("Shuffle")
                        .on_click(RecycledListMsg::Shuffle)
                        .accessibility_label("Shuffle rows"),
                ),
        )
        .child(
            List::new(items)
                .item_height(56)
                .buffer(3)
                .recycled()
                .row_transition(180)
                .key(|row| row.clone())
                .row(move |row| {
                    let label = if alt {
                        format!("{row} · updated")
                    } else {
                        row.clone()
                    };
                    Row::new()
                        .width_percent(1.0)
                        .height(56)
                        .padding_each(EdgeInsets::symmetric(10, 6))
                        .spacing(8)
                        .align_items(Align::Center)
                        .background(COLOR_SURFACE)
                        .corner_radius(8)
                        .child(Text::new(label).size(15).grow(1.0))
                        .child(
                            Button::new("Tap")
                                .on_click(RecycledListMsg::Tap)
                                .accessibility_label(format!("Tap {row}")),
                        )
                        .into()
                }),
        )
        .into()
}
