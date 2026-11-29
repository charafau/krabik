//! Pieces every screen draws the same way: a spinner while loading, and an
//! error with a "Retry" when trying again can help.

use krabik_ui_dsl::ui::{
    Align, Button, Color, Column, Justify, ProgressIndicator, Text, TextRole, Widget,
};

use crate::core::error::AppError;

/// A spinner in the middle of the screen.
pub fn loading<M: 'static>() -> Widget<M> {
    Column::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .child(
            ProgressIndicator::indeterminate()
                .width(32)
                .height(32)
                .accessibility_label("Loading"),
        )
        .into()
}

/// The error, in words, with a "Retry" button that sends `retry` when the
/// error says trying again may work.
pub fn failure<M>(error: &AppError, retry: M) -> Widget<M>
where
    M: Clone + Send + Sync + 'static,
{
    let mut column = Column::new()
        .padding(16)
        .spacing(12)
        .width_percent(1.0)
        .background(Color::ERROR_CONTAINER)
        .corner_radius(12)
        .child(
            Text::new(error.to_string())
                .style(TextRole::BodyLarge)
                .color(Color::ON_ERROR_CONTAINER),
        );
    if error.can_retry() {
        column = column.child(Button::filled("Retry").on_click(retry));
    }
    column.into()
}
