//! Bottom sheet: a button asks for a platform-native bottom sheet, and an
//! alert offers more choices than an alert has button slots.
//!
//! The sheet and the alert are not part of the page: the app shows them
//! from `App::sheet` and `App::dialog` while this state says they are open.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::ui::{Button, Text, Widget};

use crate::common::{COLOR_MUTED, COLOR_TEXT, body, caption, page};

// State

#[derive(Debug, Default)]
pub struct BottomSheetState {
    sheet_open: bool,
    /// Whether the sheet shows its extra rows.
    more: bool,
    /// The alert with four choices, and the one that was picked.
    choices_open: bool,
    label: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BottomSheetMsg {
    OpenSheet,
    CloseSheet,
    /// Shows or hides the extra rows of the sheet, which changes its height.
    More,
    OpenChoices,
    /// One of the choices was made.
    Choose(&'static str),
    CloseChoices,
}

impl BottomSheetState {
    pub fn update(&mut self, msg: BottomSheetMsg) -> Command<BottomSheetMsg> {
        match msg {
            BottomSheetMsg::OpenSheet => self.sheet_open = true,
            BottomSheetMsg::CloseSheet => {
                self.sheet_open = false;
                self.more = false;
            }
            BottomSheetMsg::More => self.more = !self.more,
            BottomSheetMsg::OpenChoices => self.choices_open = true,
            BottomSheetMsg::Choose(label) => {
                self.label = Some(label);
                self.choices_open = false;
            }
            BottomSheetMsg::CloseChoices => self.choices_open = false,
        }
        Command::none()
    }

    pub fn sheet_open(&self) -> bool {
        self.sheet_open
    }

    pub fn choices_open(&self) -> bool {
        self.choices_open
    }
}

// View

pub fn view(state: &BottomSheetState) -> Widget<BottomSheetMsg> {
    page(
        "Bottom sheet",
        "A Rust button asks the session to present a platform-native bottom sheet.",
        body![
            Button::new("Open bottom sheet")
                .on_click(BottomSheetMsg::OpenSheet)
                .width_percent(1.0),
            caption(
                "Android uses a Material BottomSheetDialogFragment; iOS uses UISheetPresentationController. Both size the sheet to its content.",
            ),
            caption("Close it with the sheet's button or drag it down."),
            Button::new("Choose a label")
                .on_click(BottomSheetMsg::OpenChoices)
                .width_percent(1.0),
            caption(&format!("Label: {}", state.label.unwrap_or("none"))),
        ],
    )
}

/// The content of the native bottom sheet. "More filters" adds rows, and
/// the sheet grows to fit them.
///
/// A sheet cannot be mapped like a widget, so it is built straight in the
/// app's message type: `wrap` turns this example's messages into it.
pub fn sheet<M>(state: &BottomSheetState, wrap: impl Fn(BottomSheetMsg) -> M) -> BottomSheet<M>
where
    M: Clone + Send + Sync + 'static,
{
    let mut sheet = BottomSheet::new()
        .on_dismiss(wrap(BottomSheetMsg::CloseSheet))
        .child(Text::new("Filters").size(20).bold().color(COLOR_TEXT))
        .child(
            Text::new("The native sheet provides the surface, drag handle and dismissal.")
                .size(15)
                .color(COLOR_MUTED),
        )
        .child(
            Button::new(if state.more {
                "Fewer filters"
            } else {
                "More filters"
            })
            .on_click(wrap(BottomSheetMsg::More)),
        );
    if state.more {
        for filter in ["Unread only", "With attachments", "From this week"] {
            sheet = sheet.child(Text::new(filter).size(16).color(COLOR_TEXT));
        }
    }
    sheet.child(Button::new("Close").on_click(wrap(BottomSheetMsg::CloseSheet)))
}

/// An alert with more choices than an alert has button slots. Android
/// stacks them as a list; iOS stacks its buttons by itself.
pub fn choices<M>(wrap: impl Fn(BottomSheetMsg) -> M) -> Dialog<M>
where
    M: Clone + Send + Sync + 'static,
{
    Dialog::new("Choose a label")
        .message("Every choice is offered, in this order.")
        .button("Red", wrap(BottomSheetMsg::Choose("Red")))
        .button("Green", wrap(BottomSheetMsg::Choose("Green")))
        .button("Blue", wrap(BottomSheetMsg::Choose("Blue")))
        .button("Yellow", wrap(BottomSheetMsg::Choose("Yellow")))
        .cancel("Cancel", wrap(BottomSheetMsg::CloseChoices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_the_sheet_folds_its_extra_rows() {
        let mut state = BottomSheetState::default();
        let _ = state.update(BottomSheetMsg::OpenSheet);
        let _ = state.update(BottomSheetMsg::More);
        assert!(state.sheet_open && state.more);
        let _ = state.update(BottomSheetMsg::CloseSheet);
        assert!(!state.sheet_open && !state.more);
    }

    #[test]
    fn a_choice_closes_the_alert_and_names_the_label() {
        let mut state = BottomSheetState::default();
        let _ = state.update(BottomSheetMsg::OpenChoices);
        let _ = state.update(BottomSheetMsg::Choose("Blue"));
        assert!(!state.choices_open);
        assert_eq!(state.label, Some("Blue"));
    }
}
