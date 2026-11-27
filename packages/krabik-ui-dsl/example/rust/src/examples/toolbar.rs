//! Toolbar: the native app bar, with a subtitle, actions and a menu, is
//! configured on the Scaffold, not by page content.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::scaffold::AppBar;
use krabik_ui_dsl::ui::{Icon, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_TEXT, body, caption, page};

// State

/// How often a toolbar item was tapped, and which one last.
#[derive(Debug, Default)]
pub struct ToolbarState {
    taps: usize,
    last: String,
}

/// A native toolbar item was tapped.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolbarMsg {
    Item(&'static str),
}

impl ToolbarState {
    pub fn update(&mut self, msg: ToolbarMsg) -> Command<ToolbarMsg> {
        match msg {
            ToolbarMsg::Item(item) => {
                self.taps += 1;
                self.last = item.to_string();
            }
        }
        Command::none()
    }
}

// View

/// The app bar: the screen's title plus everything this example adds.
pub fn app_bar(title: &str) -> AppBar<ToolbarMsg> {
    AppBar::new(title)
        .subtitle("Host-level native chrome")
        .back_title("Back")
        .action("Refresh", ToolbarMsg::Item("Refresh"))
        .action_with_icon(
            "Save",
            Icon::new().drawable("ic_save").sf("square.and.arrow.down"),
            ToolbarMsg::Item("Save"),
        )
        .menu_item("Settings", ToolbarMsg::Item("Settings"))
        .menu_item("Help", ToolbarMsg::Item("Help"))
}

pub fn view(state: &ToolbarState) -> Widget<ToolbarMsg> {
    page(
        "Toolbar",
        "The native app bar is configured on the Scaffold, not by page content.",
        body![
            Text::new(format!("Toolbar taps: {}", state.taps))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(if state.last.is_empty() {
                "No toolbar action yet.".to_string()
            } else {
                format!("Last action: {}", state.last)
            })
            .size(18)
            .color(COLOR_ACCENT),
            caption(
                "Tap Refresh or Save in the native bar. The subtitle and actions come from the Screen description.",
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_items_and_remembers_the_last() {
        let mut state = ToolbarState::default();
        let _ = state.update(ToolbarMsg::Item("Refresh"));
        let _ = state.update(ToolbarMsg::Item("Save"));
        assert_eq!(state.taps, 2);
        assert_eq!(state.last, "Save");
    }
}
