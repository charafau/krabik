//! Loading states: a panel that is a spinner, an error, an empty message or
//! the content, chosen with a `match` at the root of `view!`.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Button, Color, Column, ProgressIndicator, RadioButton, Row, Text, TextRole, Widget,
};
use krabik_ui_dsl::view;

use crate::common::{COLOR_SURFACE, COLOR_TEXT, caption, page};

/// What the panel is showing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Loading,
    Failed,
    Empty,
    Ready,
}

/// Every phase with the label of its radio button.
const PHASES: [(Phase, &str); 4] = [
    (Phase::Loading, "Loading"),
    (Phase::Failed, "Failed"),
    (Phase::Empty, "Empty"),
    (Phase::Ready, "Ready"),
];

/// The rows the panel shows when it is ready.
const FRUITS: [&str; 3] = ["Apple", "Banana", "Cherry"];

// State

#[derive(Debug, Default)]
pub struct MacroStatesState {
    phase: Phase,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MacroStatesMsg {
    Show(Phase),
}

impl MacroStatesState {
    pub fn update(&mut self, msg: MacroStatesMsg) -> Command<MacroStatesMsg> {
        match msg {
            MacroStatesMsg::Show(phase) => self.phase = phase,
        }
        Command::none()
    }
}

// View

pub fn view(state: &MacroStatesState) -> Widget<MacroStatesMsg> {
    page(
        "Loading states",
        "The panel below is one view! whose root is a match: each arm is a whole tree.",
        vec![picker(state), panel(state.phase)],
    )
}

/// A radio button per phase.
fn picker(state: &MacroStatesState) -> Widget<MacroStatesMsg> {
    view! {
        Row(.fill_width, spacing: 8) {
            for (phase, label) in PHASES {
                RadioButton(label, state.phase == phase, on_toggle: move |_| MacroStatesMsg::Show(phase))
            }
        }
    }
}

/// The panel: a different tree for each phase. `.center` puts the spinner
/// and the messages in the middle of the panel.
fn panel(phase: Phase) -> Widget<MacroStatesMsg> {
    view! {
        match phase {
            Phase::Loading => Column(.fill_width, .center, height: 200, background: COLOR_SURFACE, corner_radius: 12) {
                ProgressIndicator::indeterminate(width: 32, height: 32, accessibility_label: "Loading")
            },
            Phase::Failed => Column(
                .fill_width,
                .center,
                height: 200,
                spacing: 12,
                background: Color::ERROR_CONTAINER,
                corner_radius: 12,
            ) {
                Text("Could not load the fruit.", style: TextRole::BodyLarge, color: Color::ON_ERROR_CONTAINER)
                Button::filled("Retry", on_click: MacroStatesMsg::Show(Phase::Loading))
            },
            Phase::Empty => Column(.fill_width, .center, height: 200, background: COLOR_SURFACE, corner_radius: 12) {
                caption("No fruit yet.")
            },
            Phase::Ready => {
                let count = FRUITS.len();
                Column(.fill_width, padding: 16, spacing: 8, background: COLOR_SURFACE, corner_radius: 12) {
                    Text(format!("{count} fruits"), style: TextRole::TitleMedium, color: COLOR_TEXT)
                    for fruit in FRUITS {
                        Text(fruit, size: 16, color: COLOR_TEXT)
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_phase_draws_its_own_tree() {
        let text = |phase| format!("{:?}", panel(phase));
        assert!(text(Phase::Loading).contains("Loading"));
        assert!(text(Phase::Failed).contains("Retry"));
        assert!(text(Phase::Empty).contains("No fruit yet."));
        assert!(text(Phase::Ready).contains("3 fruits") && text(Phase::Ready).contains("Cherry"));
    }

    #[test]
    fn retry_goes_back_to_loading() {
        let mut state = MacroStatesState {
            phase: Phase::Failed,
        };
        let _ = state.update(MacroStatesMsg::Show(Phase::Loading));
        assert_eq!(state.phase, Phase::Loading);
    }
}
