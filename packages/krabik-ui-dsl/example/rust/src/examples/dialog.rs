//! Dialog: a system alert, opened straight from the catalog. It has no page
//! of its own; the app shows it from `App::dialog` while it is open.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::presentation::Dialog;

// State

#[derive(Debug, Default)]
pub struct DialogState {
    open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DialogMsg {
    Open,
    Close,
}

impl DialogState {
    pub fn update(&mut self, msg: DialogMsg) -> Command<DialogMsg> {
        match msg {
            DialogMsg::Open => self.open = true,
            DialogMsg::Close => self.open = false,
        }
        Command::none()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

// View

/// The alert. A dialog cannot be mapped like a widget, so it is built
/// straight in the app's message type: `wrap` turns this example's messages
/// into it.
pub fn dialog<M>(wrap: impl Fn(DialogMsg) -> M) -> Dialog<M>
where
    M: Clone + Send + Sync + 'static,
{
    Dialog::new("Delete task?")
        .message("This cannot be undone.")
        .cancel("Cancel", wrap(DialogMsg::Close))
        .destructive("Delete", wrap(DialogMsg::Close))
}
