//! The new post screen: two fields, their errors, and "Publish".

use krabik_ui_dsl::ui::{
    Button, Color, Column, ProgressIndicator, ScrollView, Text, TextField, TextRole, Widget,
};

use crate::ui::common::failure;
use crate::ui::load::Load;
use crate::ui::new_post::state::NewPostState;
use crate::ui::new_post::view_model::NewPostMsg;

pub fn view(state: &NewPostState) -> Widget<NewPostMsg> {
    let saving = state.saving.is_loading();
    let mut column = Column::new()
        .padding(16)
        .spacing(8)
        .width_percent(1.0)
        .child(Text::new("Title").style(TextRole::LabelLarge))
        .child(
            TextField::new(state.title.clone())
                .placeholder("What is it about?")
                .on_change(NewPostMsg::Title)
                .accessibility_label("Title")
                .width_percent(1.0),
        );
    column = with_error(column, state.error("Title"));
    column = column
        .child(Text::new("Body").style(TextRole::LabelLarge))
        .child(
            TextField::new(state.body.clone())
                .placeholder("Say it in a few sentences")
                .multiline(true)
                .on_change(NewPostMsg::Body)
                .accessibility_label("Body")
                .width_percent(1.0),
        );
    column = with_error(column, state.error("Body"));
    column = column.child(
        Button::filled(if saving { "Publishing…" } else { "Publish" })
            .on_click(NewPostMsg::Publish)
            .enabled(!saving),
    );
    if saving {
        column = column.child(ProgressIndicator::indeterminate().width_percent(1.0));
    }
    if let Load::Failed(error) = &state.saving {
        column = column.child(failure(error, NewPostMsg::Publish));
    }
    ScrollView::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .child(column)
        .into()
}

fn with_error(column: Column<NewPostMsg>, error: Option<&str>) -> Column<NewPostMsg> {
    match error {
        Some(message) => column.child(
            Text::new(message)
                .style(TextRole::BodySmall)
                .color(Color::ERROR),
        ),
        None => column,
    }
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
