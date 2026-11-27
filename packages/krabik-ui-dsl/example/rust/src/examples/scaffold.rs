//! Scaffold: a screen's native chrome. The app bar, a floating action
//! button, a snackbar and a drawer.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::scaffold::{Drawer, DrawerItem, Fab, Scaffold, Snackbar};
use krabik_ui_dsl::ui::{Button, Icon, Text, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

/// The sections the drawer switches between.
pub const DRAWER_SECTIONS: [&str; 3] = ["Inbox", "Archive", "Settings"];

// State

#[derive(Debug, Default)]
pub struct ScaffoldState {
    /// Items added with the floating action button.
    items: u32,
    snackbar: bool,
    drawer_open: bool,
    section: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScaffoldMsg {
    /// The floating action button added an item.
    Add,
    /// The snackbar's Undo took the last item back.
    Undo,
    /// The snackbar went away by itself.
    SnackbarGone,
    /// The drawer was opened or closed.
    Drawer(bool),
    /// A drawer section was picked.
    Go(usize),
}

impl ScaffoldState {
    pub fn update(&mut self, msg: ScaffoldMsg) -> Command<ScaffoldMsg> {
        match msg {
            ScaffoldMsg::Add => {
                self.items += 1;
                self.snackbar = true;
            }
            ScaffoldMsg::Undo => {
                self.items = self.items.saturating_sub(1);
                self.snackbar = false;
            }
            ScaffoldMsg::SnackbarGone => self.snackbar = false,
            ScaffoldMsg::Drawer(open) => self.drawer_open = open,
            ScaffoldMsg::Go(index) => {
                self.section = index.min(DRAWER_SECTIONS.len() - 1);
                self.drawer_open = false;
            }
        }
        Command::none()
    }
}

// View

pub fn view(state: &ScaffoldState) -> Widget<ScaffoldMsg> {
    page(
        "Scaffold",
        "A screen's native chrome: app bar, floating action button, snackbar and drawer.",
        body![
            Text::new(format!("Section: {}", DRAWER_SECTIONS[state.section]))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(format!("Items: {}", state.items))
                .size(18)
                .color(COLOR_TEXT),
            caption("The Add button floats over the content and adds an item."),
            caption("Each addition shows a snackbar; Undo takes the item back."),
            Button::new("Open drawer")
                .on_click(ScaffoldMsg::Drawer(true))
                .width_percent(1.0),
            caption("The drawer also opens with a swipe from the leading edge on Android."),
        ],
    )
}

/// The floating action button, drawer and snackbar around the page.
pub fn chrome(state: &ScaffoldState, scaffold: Scaffold<ScaffoldMsg>) -> Scaffold<ScaffoldMsg> {
    scaffold
        .floating_action_button(
            Fab::new("Add")
                .icon(Icon::new().drawable("ic_add").sf("plus"))
                .on_click(ScaffoldMsg::Add),
        )
        .drawer(
            Drawer::new(DRAWER_SECTIONS.map(DrawerItem::new))
                .selected(state.section)
                .open(state.drawer_open)
                .on_select(ScaffoldMsg::Go)
                .on_open(ScaffoldMsg::Drawer(true))
                .on_close(ScaffoldMsg::Drawer(false)),
        )
        .snackbar(state.snackbar.then(|| {
            Snackbar::new(format!("Added item {}", state.items))
                .action("Undo", ScaffoldMsg::Undo)
                .on_dismiss(ScaffoldMsg::SnackbarGone)
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_shows_a_snackbar_and_undo_takes_it_back() {
        let mut state = ScaffoldState::default();
        let _ = state.update(ScaffoldMsg::Add);
        let _ = state.update(ScaffoldMsg::Add);
        assert_eq!(state.items, 2);
        assert!(state.snackbar);
        let _ = state.update(ScaffoldMsg::Undo);
        assert_eq!(state.items, 1);
        assert!(!state.snackbar);
    }

    #[test]
    fn picking_a_section_closes_the_drawer() {
        let mut state = ScaffoldState::default();
        let _ = state.update(ScaffoldMsg::Drawer(true));
        let _ = state.update(ScaffoldMsg::Go(9));
        assert_eq!(state.section, DRAWER_SECTIONS.len() - 1);
        assert!(!state.drawer_open);
    }
}
