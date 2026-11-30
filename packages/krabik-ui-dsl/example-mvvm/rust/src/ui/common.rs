//! Pieces every screen draws the same way: a spinner while loading, and an
//! error with a "Retry" when trying again can help.

use krabik_ui_dsl::ui::{Button, Color, Column, ProgressIndicator, Text, TextRole, Widget};
use krabik_ui_dsl::view;

use crate::core::error::AppError;

/// A spinner in the middle of the screen.
pub fn loading<M: 'static>() -> Widget<M> {
    view! {
        Column(.fill, .center) {
            ProgressIndicator::indeterminate(width: 32, height: 32, accessibility_label: "Loading")
        }
    }
}

/// The error, in words, with a "Retry" button that sends `retry` when the
/// error says trying again may work.
pub fn failure<M>(error: &AppError, retry: M) -> Widget<M>
where
    M: Clone + Send + Sync + 'static,
{
    view! {
        Column(
            .fill_width,
            padding: 16,
            spacing: 12,
            background: Color::ERROR_CONTAINER,
            corner_radius: 12,
        ) {
            Text(error.to_string(), style: TextRole::BodyLarge, color: Color::ON_ERROR_CONTAINER)
            if error.can_retry() {
                Button::filled("Retry", on_click: retry)
            }
        }
    }
}
