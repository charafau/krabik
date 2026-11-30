//! The new post screen: two fields, their errors, and "Publish".

use krabik_ui_dsl::ui::{
    Button, Color, Column, ProgressIndicator, ScrollView, Text, TextField, TextRole, Widget,
};
use krabik_ui_dsl::view;

use crate::ui::common::failure;
use crate::ui::load::Load;
use crate::ui::new_post::state::NewPostState;
use crate::ui::new_post::view_model::NewPostMsg;

pub fn view(state: &NewPostState) -> Widget<NewPostMsg> {
    let saving = state.saving.is_loading();
    view! {
        ScrollView(.fill) {
            Column(.fill_width, padding: 16, spacing: 8) {
                Text("Title", style: TextRole::LabelLarge)
                TextField(
                    state.title.clone(),
                    .fill_width,
                    placeholder: "What is it about?",
                    on_change: NewPostMsg::Title,
                    accessibility_label: "Title",
                )
                if let Some(message) = state.error("Title") {
                    field_error(message)
                }
                Text("Body", style: TextRole::LabelLarge)
                TextField(
                    state.body.clone(),
                    .fill_width,
                    placeholder: "Say it in a few sentences",
                    multiline: true,
                    on_change: NewPostMsg::Body,
                    accessibility_label: "Body",
                )
                if let Some(message) = state.error("Body") {
                    field_error(message)
                }
                Button::filled(
                    if saving { "Publishing…" } else { "Publish" },
                    on_click: NewPostMsg::Publish,
                    enabled: !saving,
                )
                if saving {
                    ProgressIndicator::indeterminate(.fill_width)
                }
                if let Load::Failed(error) = &state.saving {
                    failure(error, NewPostMsg::Publish)
                }
            }
        }
    }
}

/// What is wrong with the field above it.
fn field_error(message: &str) -> Text<NewPostMsg> {
    Text::new(message)
        .style(TextRole::BodySmall)
        .color(Color::ERROR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::error::FieldError;

    #[test]
    fn field_errors_show_under_their_fields() {
        let state = NewPostState {
            errors: vec![FieldError {
                field: "Body",
                message: "Write at least 10 characters.".into(),
            }],
            ..NewPostState::default()
        };
        assert!(format!("{:?}", view(&state)).contains("Write at least 10 characters."));
    }
}
