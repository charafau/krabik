//! Text field: a controlled value that every keystroke updates; return
//! submits it.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Text, TextField, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

// State

/// What is typed, and what was submitted last.
#[derive(Debug, Default)]
pub struct TextFieldState {
    name: String,
    submitted: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextFieldMsg {
    Name(String),
    Submit,
}

impl TextFieldState {
    pub fn update(&mut self, msg: TextFieldMsg) -> Command<TextFieldMsg> {
        match msg {
            TextFieldMsg::Name(name) => {
                self.name = name;
                self.submitted.clear();
            }
            TextFieldMsg::Submit => self.submitted = self.name.clone(),
        }
        Command::none()
    }
}

// View

pub fn view(state: &TextFieldState) -> Widget<TextFieldMsg> {
    let submitted = if state.submitted.is_empty() {
        "Press return to submit.".to_string()
    } else {
        format!("Submitted: {}", state.submitted)
    };
    page(
        "Text field",
        "Every keystroke updates the controlled value; return submits it.",
        body![
            TextField::new(state.name.clone())
                .placeholder("Type your name")
                .on_change(TextFieldMsg::Name)
                .on_submit(TextFieldMsg::Submit)
                .accessibility_label("Name")
                .width_percent(1.0),
            Text::new(format!("Value: {}", state.name))
                .size(16)
                .color(COLOR_TEXT),
            caption(&submitted),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_then_return_submits_and_typing_again_clears_it() {
        let mut state = TextFieldState::default();
        let _ = state.update(TextFieldMsg::Name("Ada".to_string()));
        assert_eq!(state.name, "Ada");
        let _ = state.update(TextFieldMsg::Submit);
        assert_eq!(state.submitted, "Ada");
        let _ = state.update(TextFieldMsg::Name("Ad".to_string()));
        assert!(state.submitted.is_empty());
    }
}
