//! Enter & exit: created nodes fade and scale in; removed nodes animate out
//! before they are detached.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{AnimationCurve, Button, Column, Row, Spacer, Text, Widget};

use crate::common::{COLOR_DONE, COLOR_MUTED, COLOR_SURFACE, COLOR_TEXT, body, page};

/// The most cards the page shows.
const MAX_CARDS: usize = 4;

// State

#[derive(Debug)]
pub struct EnterExitState {
    cards: usize,
}

impl Default for EnterExitState {
    fn default() -> Self {
        Self { cards: 2 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EnterExitMsg {
    Add,
    Remove,
}

impl EnterExitState {
    pub fn update(&mut self, msg: EnterExitMsg) -> Command<EnterExitMsg> {
        match msg {
            EnterExitMsg::Add => self.cards = (self.cards + 1).min(MAX_CARDS),
            EnterExitMsg::Remove => self.cards = self.cards.saturating_sub(1),
        }
        Command::none()
    }
}

// View

pub fn view(state: &EnterExitState) -> Widget<EnterExitMsg> {
    let mut cards = Column::new()
        .animate(320)
        .animation_curve(AnimationCurve::spring(0.75, 0.3))
        .spacing(10)
        .width_percent(1.0);
    for index in 0..state.cards {
        cards = cards.child(
            Row::new()
                .key(format!("card-{index}"))
                .animate(280)
                .animate_enter(220)
                .enter_curve(AnimationCurve::spring(0.7, 0.3))
                .animate_exit(160)
                .exit_curve(AnimationCurve::EaseIn)
                .background(if index % 2 == 0 {
                    COLOR_SURFACE
                } else {
                    COLOR_DONE
                })
                .corner_radius(12)
                .padding(14)
                .width_percent(1.0)
                .child(
                    Text::new(format!("Card {}", index + 1))
                        .bold()
                        .color(COLOR_TEXT),
                )
                .child(Spacer::new())
                .child(Text::new("fades and scales").color(COLOR_MUTED)),
        );
    }
    page(
        "Enter & exit",
        "Created nodes fade and scale in; removed nodes animate out before detaching.",
        body![
            Row::new()
                .spacing(10)
                .child(
                    Button::new("Add card")
                        .on_click(EnterExitMsg::Add)
                        .enabled(state.cards < MAX_CARDS),
                )
                .child(
                    Button::new("Remove card")
                        .on_click(EnterExitMsg::Remove)
                        .enabled(state.cards > 0),
                ),
            Text::new(format!("{} cards", state.cards))
                .size(18)
                .color(COLOR_TEXT),
            cards,
            Text::new("This caption moves as cards are added or removed.")
                .color(COLOR_MUTED)
                .animate(320),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_stay_between_none_and_four() {
        let mut state = EnterExitState::default();
        for _ in 0..6 {
            let _ = state.update(EnterExitMsg::Add);
        }
        assert_eq!(state.cards, MAX_CARDS);
        for _ in 0..6 {
            let _ = state.update(EnterExitMsg::Remove);
        }
        assert_eq!(state.cards, 0);
    }
}
