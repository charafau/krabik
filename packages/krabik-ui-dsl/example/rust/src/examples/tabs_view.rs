//! Tabs view: a tab strip and a pager share one message and one selected
//! index.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Color, Column, TabsView, Text, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

// State

#[derive(Debug, Default)]
pub struct TabsViewState {
    selected: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TabsViewMsg {
    Select(usize),
}

impl TabsViewState {
    pub fn update(&mut self, msg: TabsViewMsg) -> Command<TabsViewMsg> {
        match msg {
            TabsViewMsg::Select(index) => self.selected = index.min(2),
        }
        Command::none()
    }
}

// View

pub fn view(state: &TabsViewState) -> Widget<TabsViewMsg> {
    let selected = state.selected.min(2);
    let page_body =
        |title: &'static str, detail: &'static str, color: Color| -> Widget<TabsViewMsg> {
            Column::new()
                .background(color)
                .padding(20)
                .spacing(8)
                .child(Text::new(title).size(22).bold().color(0xFFFF_FFFF))
                .child(Text::new(detail).size(15).color(0xFFFF_FFFF))
                .into()
        };
    page(
        "Tabs view",
        "A tab strip and pager share one action and one selected index.",
        body![
            Text::new(format!(
                "Selected: {}",
                ["Overview", "Details", "Settings"][selected]
            ))
            .size(18)
            .color(COLOR_TEXT),
            TabsView::new(["Overview", "Details", "Settings"])
                .selected(selected)
                .on_select(TabsViewMsg::Select)
                .height(360)
                .child(page_body(
                    "Overview page",
                    "The first tab page.",
                    Color::fixed(0xFF15_65C0),
                ))
                .child(page_body(
                    "Details page",
                    "Details page content.",
                    Color::fixed(0xFF00_897B),
                ))
                .child(page_body(
                    "Settings page",
                    "Settings page content.",
                    Color::fixed(0xFF6A_1B9A),
                )),
            caption("Tapping a tab and swiping the pager both report through on_select."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use krabik_ui_dsl::measure::ApproximateMeasure;
    use krabik_ui_dsl::render::Op;
    use krabik_ui_dsl::runtime::Runtime;
    use krabik_ui_dsl::tree::{self, NodeKind};
    use krabik_ui_dsl::widgets::LeafWidget;

    #[test]
    fn the_selection_reaches_the_pager() {
        let mut state = TabsViewState::default();
        let _ = state.update(TabsViewMsg::Select(1));
        let tree = tree::build(&view(&state));
        let pager = tree::preorder(&tree)
            .into_iter()
            .find(|node| matches!(node.kind, NodeKind::Pager(_)))
            .expect("pager");
        let NodeKind::Pager(props) = &pager.kind else {
            unreachable!()
        };
        assert_eq!(props.pages, 3);
        assert_eq!(props.selected, 1);
    }

    #[test]
    fn the_selection_updates_the_existing_tree() {
        let mut state = TabsViewState::default();
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let viewport = krabik_ui_dsl::geometry::Size::new(390.0, 800.0);
        runtime.update(&view(&state), viewport);
        let _ = state.update(TabsViewMsg::Select(1));
        let update = runtime.update(&view(&state), viewport);
        // The pager and the tab strip are updated in place: nothing is torn
        // down and rebuilt.
        assert!(update.ops.iter().any(|op| matches!(
            op,
            Op::Update(node) if matches!(&node.kind, NodeKind::Pager(p) if p.selected == 1)
        )));
        assert!(update.ops.iter().any(|op| matches!(
            op,
            Op::Update(node) if matches!(&node.kind, NodeKind::Leaf(LeafWidget::TabBar(p)) if p.selected == 1)
        )));
        assert!(
            !update
                .ops
                .iter()
                .any(|op| matches!(op, Op::Create(_) | Op::Remove { .. }))
        );
    }
}
