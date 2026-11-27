//! List gestures: swipe a row away, hold and drag it elsewhere, and section
//! headers that stay at the top.

use std::sync::Arc;

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Align, Button, Color, Column, EdgeInsets, List, Row, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, COLOR_TEXT, caption};

/// One row of the list gestures page: a section header or an entry.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: u32,
    label: String,
    header: bool,
}

fn entries() -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut id = 0;
    for section in ["Fruit", "Vegetables", "Grains", "Spices"] {
        id += 1;
        entries.push(Entry {
            id,
            label: section.to_owned(),
            header: true,
        });
        for number in 1..=7 {
            id += 1;
            entries.push(Entry {
                id,
                label: format!("{section} {number}"),
                header: false,
            });
        }
    }
    entries
}

// State

#[derive(Debug)]
pub struct ListGesturesState {
    entries: Arc<Vec<Entry>>,
}

impl Default for ListGesturesState {
    fn default() -> Self {
        Self {
            entries: Arc::new(entries()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ListGesturesMsg {
    /// A row was swiped away.
    Dismiss(u32),
    /// A row was dragged from one index to another.
    Move(usize, usize),
    Reset,
}

impl ListGesturesState {
    pub fn update(&mut self, msg: ListGesturesMsg) -> Command<ListGesturesMsg> {
        match msg {
            // A header stays: the list shows it again.
            ListGesturesMsg::Dismiss(id) => {
                let mut entries = (*self.entries).clone();
                entries.retain(|entry| entry.header || entry.id != id);
                self.entries = Arc::new(entries);
            }
            ListGesturesMsg::Move(from, to) => {
                let mut entries = (*self.entries).clone();
                if from < entries.len() && to < entries.len() {
                    let entry = entries.remove(from);
                    entries.insert(to, entry);
                    self.entries = Arc::new(entries);
                }
            }
            ListGesturesMsg::Reset => self.entries = Arc::new(entries()),
        }
        Command::none()
    }
}

// View

/// The list scrolls by itself and fills the screen, so the page is not in
/// the usual scroll view.
pub fn view(state: &ListGesturesState) -> Widget<ListGesturesMsg> {
    let first = state
        .entries
        .iter()
        .filter(|entry| !entry.header)
        .take(3)
        .map(|entry| entry.label.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("List gestures").size(28).bold().color(COLOR_TEXT))
        .child(caption(
            "Swipe a row away, hold and drag it elsewhere. Headers stay at the top.",
        ))
        .child(
            Row::new()
                .width_percent(1.0)
                .spacing(12)
                .align_items(Align::Center)
                .child(
                    Text::new(format!("{} rows · {first}", state.entries.len()))
                        .size(14)
                        .color(COLOR_ACCENT)
                        .grow(1),
                )
                .child(Button::new("Reset").on_click(ListGesturesMsg::Reset)),
        )
        .child(
            List::new(state.entries.clone())
                .item_height(52)
                .recycled()
                .key(|entry| entry.id.to_string())
                .sticky_header(|entry| entry.header)
                .on_dismiss(|entry| ListGesturesMsg::Dismiss(entry.id))
                .on_reorder(ListGesturesMsg::Move)
                .row(|entry| {
                    let row = Row::new()
                        .width_percent(1.0)
                        .height(52)
                        .padding_each(EdgeInsets::symmetric(16, 0))
                        .align_items(Align::Center);
                    if entry.header {
                        row.background(COLOR_ACCENT)
                            .child(
                                Text::new(entry.label.clone())
                                    .bold()
                                    .color(Color::fixed(0xFFFF_FFFF)),
                            )
                            .into()
                    } else {
                        row.background(COLOR_SURFACE)
                            .child(Text::new(entry.label.clone()))
                            .into()
                    }
                }),
        )
        .into()
}
