//! Bottom navigation: the native bar is configured on the Scaffold, like the
//! app bar; the page only draws the content above it.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::navigation::{BottomNavItem, BottomNavigation};
use krabik_ui_dsl::ui::{Icon, Text, Widget};

use crate::common::{COLOR_ACCENT, body, page};

// State

#[derive(Debug, Default)]
pub struct BottomNavigationState {
    destination: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BottomNavigationMsg {
    Select(usize),
}

impl BottomNavigationState {
    pub fn update(&mut self, msg: BottomNavigationMsg) -> Command<BottomNavigationMsg> {
        match msg {
            BottomNavigationMsg::Select(index) => self.destination = index.min(2),
        }
        Command::none()
    }
}

// View

pub fn view(state: &BottomNavigationState) -> Widget<BottomNavigationMsg> {
    let content = match state.destination.min(2) {
        0 => "Home destination",
        1 => "Search destination",
        _ => "Settings destination",
    };
    page(
        "Bottom navigation",
        "The native bar is configured on the Scaffold, like the app bar; the page only draws the content above it.",
        body![Text::new(content).size(20).color(COLOR_ACCENT)],
    )
}

/// The native bar, declared on the screen's scaffold.
pub fn bar(state: &BottomNavigationState) -> BottomNavigation<BottomNavigationMsg> {
    BottomNavigation::new([
        BottomNavItem::new("Home", Icon::new().drawable("ic_home").sf("house.fill")),
        BottomNavItem::new(
            "Search",
            Icon::new().drawable("ic_search").sf("magnifyingglass"),
        ),
        BottomNavItem::new(
            "Settings",
            Icon::new().drawable("ic_settings").sf("gearshape.fill"),
        ),
    ])
    .selected(state.destination.min(2))
    .on_select(BottomNavigationMsg::Select)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selection_stays_on_one_of_three() {
        let mut state = BottomNavigationState::default();
        let _ = state.update(BottomNavigationMsg::Select(2));
        assert_eq!(state.destination, 2);
        let _ = state.update(BottomNavigationMsg::Select(9));
        assert_eq!(state.destination, 2);
    }
}
