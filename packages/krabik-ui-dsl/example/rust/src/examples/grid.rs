//! Grid: three columns of numbered tiles in a recycled list.

use std::sync::Arc;

use krabik_ui_dsl::ui::{Align, Column, Container, Grid, Justify, Text, Widget};

use crate::common::{COLOR_SURFACE, COLOR_TEXT, caption};

// State

/// The tiles. They never change, and they are shared so a render does not
/// copy them.
#[derive(Debug)]
pub struct GridState {
    tiles: Arc<Vec<u32>>,
}

impl Default for GridState {
    fn default() -> Self {
        Self {
            tiles: Arc::new((1..=60).collect()),
        }
    }
}

// View

/// The grid fills the screen, so the page is not in the usual scroll view.
/// It sends no messages.
pub fn view<M: 'static>(state: &GridState) -> Widget<M> {
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Grid").size(28).bold().color(COLOR_TEXT))
        .child(caption("A list with three equally wide items on a line."))
        .child(
            Grid::new(state.tiles.clone())
                .columns(3)
                .spacing(8)
                .cell_height(72)
                .recycled()
                .key(|tile| tile.to_string())
                .cell(|tile| {
                    Container::new()
                        .height(72)
                        .background(COLOR_SURFACE)
                        .corner_radius(10)
                        .align_items(Align::Center)
                        .justify_content(Justify::Center)
                        .accessibility_label(format!("Tile {tile}"))
                        .child(Text::new(format!("{tile}")).size(18).bold())
                        .into()
                }),
        )
        .into()
}
