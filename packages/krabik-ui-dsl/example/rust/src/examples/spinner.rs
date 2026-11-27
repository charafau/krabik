//! Spinner: an indeterminate indicator for work whose end is not known. It
//! has no state.

use krabik_ui_dsl::ui::{ProgressIndicator, Widget};

use crate::common::{COLOR_ACCENT, body, caption, page};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
    page(
        "Spinner",
        "An indeterminate indicator for work whose end is not known.",
        body![
            ProgressIndicator::indeterminate()
                .color(COLOR_ACCENT)
                .accessibility_label("Loading spinner")
                .width(32)
                .height(32),
            caption("The spinner animates until the node is removed."),
        ],
    )
}
