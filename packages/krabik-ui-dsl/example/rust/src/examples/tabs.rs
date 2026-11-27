//! Tabs: a tab bar reports the tapped index; the app owns the selected
//! content.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{TabBar, Tabs, Text, Widget};

use crate::common::{COLOR_TEXT, caption, page};

// State

#[derive(Debug, Default)]
pub struct TabsState {
    tab: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TabsMsg {
    Select(usize),
}

impl TabsState {
    pub fn update(&mut self, msg: TabsMsg) -> Command<TabsMsg> {
        match msg {
            TabsMsg::Select(index) => self.tab = index.min(2),
        }
        Command::none()
    }
}

// View

pub fn view(state: &TabsState) -> Widget<TabsMsg> {
    let content = match state.tab {
        0 => "Overview: the first tab is selected by default.",
        1 => "Details: the app owns the selected index.",
        _ => "Settings: tapping a tab sends the selected index.",
    };
    page(
        "Tabs",
        "A tab bar reports the tapped index; the app owns the selected content.",
        vec![
            Tabs::new(["Overview", "Details", "Settings"])
                .selected(state.tab)
                .on_select(TabsMsg::Select)
                .child(Text::new(content).size(18).color(COLOR_TEXT).padding(16))
                .into(),
            caption("Tabs composes a TabBar above application-owned content.").into(),
            TabBar::new(["Day", "Week", "Month"])
                .selected(state.tab.min(2))
                .on_select(TabsMsg::Select)
                .accessibility_label("Period")
                .into(),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use krabik_ui_dsl::tree::{self, NodeKind};
    use krabik_ui_dsl::widgets::LeafWidget;

    #[test]
    fn the_page_contains_both_tab_bars() {
        let tree = tree::build(&view(&TabsState::default()));
        let bars: Vec<_> = tree::preorder(&tree)
            .into_iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Leaf(LeafWidget::TabBar(props)) => Some(props),
                _ => None,
            })
            .collect();
        assert_eq!(bars.len(), 2);
        assert!(bars.iter().all(|props| !props.tabs.is_empty()));
    }

    #[test]
    fn the_selected_tab_stays_in_range() {
        let mut state = TabsState::default();
        let _ = state.update(TabsMsg::Select(2));
        assert_eq!(state.tab, 2);
        let _ = state.update(TabsMsg::Select(9));
        assert_eq!(state.tab, 2);
    }
}
