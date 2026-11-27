//! View pager: swipe between pages, or let the app change the selected one.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Color, Column, Pager, Text, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

// State

#[derive(Debug, Default)]
pub struct PagerState {
    page: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PagerMsg {
    Select(usize),
}

impl PagerState {
    pub fn update(&mut self, msg: PagerMsg) -> Command<PagerMsg> {
        match msg {
            PagerMsg::Select(index) => self.page = index.min(2),
        }
        Command::none()
    }
}

// View

pub fn view(state: &PagerState) -> Widget<PagerMsg> {
    let selected = state.page.min(2);
    let card = |title: &'static str, body: &'static str, color: Color| -> Widget<PagerMsg> {
        Column::new()
            .background(color)
            .padding(20)
            .spacing(8)
            .child(Text::new(title).size(22).bold().color(0xFFFF_FFFF))
            .child(Text::new(body).size(15).color(0xFFFF_FFFF))
            .into()
    };
    page(
        "View pager",
        "Swipe horizontally or let the app change the selected page.",
        body![
            Text::new(format!("Page {} of 3", selected + 1))
                .size(18)
                .color(COLOR_TEXT),
            Pager::new()
                .selected(selected)
                .on_select(PagerMsg::Select)
                .height(320)
                .accessibility_label("View pager")
                .child(card("One", "The first page.", Color::fixed(0xFF15_65C0)))
                .child(card("Two", "The second page.", Color::fixed(0xFF00_897B)))
                .child(card("Three", "The third page.", Color::fixed(0xFF6A_1B9A))),
            caption("Swiping reports the settled page through on_select."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selection_stays_on_one_of_three() {
        let mut state = PagerState::default();
        let _ = state.update(PagerMsg::Select(2));
        assert_eq!(state.page, 2);
        let _ = state.update(PagerMsg::Select(9));
        assert_eq!(state.page, 2);
    }
}
