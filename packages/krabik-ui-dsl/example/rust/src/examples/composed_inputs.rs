//! Composed inputs: controls assembled from fields, icons and buttons; their
//! state is the app's.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Autocomplete, Button, Column, ExpansionTile, NumberStepper, Row, SearchBar, Stepper,
    Text, Widget,
};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, caption, page};

const CITIES: [&str; 8] = [
    "Kraków", "Kyoto", "Tokyo", "Oslo", "Osaka", "Lisbon", "London", "Toronto",
];

// State

#[derive(Debug)]
pub struct ComposedInputsState {
    expanded: bool,
    quantity: f32,
    query: String,
    searched: String,
    city: String,
    step: usize,
}

impl Default for ComposedInputsState {
    fn default() -> Self {
        Self {
            expanded: false,
            quantity: 2.0,
            query: String::new(),
            searched: String::new(),
            city: String::new(),
            step: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposedInputsMsg {
    Toggle,
    Quantity(f32),
    Query(String),
    Search,
    City(String),
    Step(usize),
}

impl ComposedInputsState {
    pub fn update(&mut self, msg: ComposedInputsMsg) -> Command<ComposedInputsMsg> {
        match msg {
            ComposedInputsMsg::Toggle => self.expanded = !self.expanded,
            ComposedInputsMsg::Quantity(value) => self.quantity = value,
            ComposedInputsMsg::Query(text) => self.query = text,
            ComposedInputsMsg::Search => self.searched = self.query.clone(),
            ComposedInputsMsg::City(text) => self.city = text,
            ComposedInputsMsg::Step(index) => self.step = index.min(2),
        }
        Command::none()
    }
}

// View

pub fn view(state: &ComposedInputsState) -> Widget<ComposedInputsMsg> {
    page(
        "Composed inputs",
        "Controls assembled from fields, icons and buttons; their state is the application's.",
        body(state),
    )
}

fn body(state: &ComposedInputsState) -> Vec<Widget<ComposedInputsMsg>> {
    let next =
        |label: &str, step: usize| Button::filled(label).on_click(ComposedInputsMsg::Step(step));
    vec![
        ExpansionTile::new("Advanced")
            .subtitle("Tap to show more")
            .expanded(state.expanded)
            .on_toggle(ComposedInputsMsg::Toggle)
            .width_percent(1.0)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .child(Text::new("Hidden until expanded"))
            .child(caption("The content fades in."))
            .into(),
        Row::new()
            .spacing(16)
            .align_items(Align::Center)
            .child(Text::new("Quantity"))
            .child(
                NumberStepper::new(state.quantity)
                    .min(1)
                    .max(5)
                    .on_change(ComposedInputsMsg::Quantity),
            )
            .into(),
        Text::new(format!("Quantity: {:.0}", state.quantity))
            .color(COLOR_ACCENT)
            .into(),
        SearchBar::new(state.query.clone())
            .placeholder("Search notes")
            .on_change(ComposedInputsMsg::Query)
            .on_submit(ComposedInputsMsg::Search)
            .width_percent(1.0)
            .into(),
        Text::new(format!(
            "Query: \"{}\" · searched: \"{}\"",
            state.query, state.searched
        ))
        .color(COLOR_ACCENT)
        .into(),
        Autocomplete::new(state.city.clone(), CITIES)
            .placeholder("City")
            .on_change(ComposedInputsMsg::City)
            .width_percent(1.0)
            .into(),
        Text::new(format!("City: {}", state.city))
            .color(COLOR_ACCENT)
            .into(),
        Stepper::new()
            .current(state.step)
            .on_step(ComposedInputsMsg::Step)
            .width_percent(1.0)
            .step(
                "Address",
                Column::new()
                    .spacing(8)
                    .align_items(Align::Start)
                    .child(caption("Where should it go?"))
                    .child(next("To payment", 1)),
            )
            .step(
                "Payment",
                Column::new()
                    .spacing(8)
                    .align_items(Align::Start)
                    .child(caption("How do you pay?"))
                    .child(next("To confirmation", 2)),
            )
            .step("Confirm", caption("Everything is in place."))
            .into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_and_steps_follow_the_messages() {
        let mut state = ComposedInputsState::default();
        let _ = state.update(ComposedInputsMsg::Query("tea".into()));
        let _ = state.update(ComposedInputsMsg::Search);
        assert_eq!(state.searched, "tea");
        let _ = state.update(ComposedInputsMsg::Step(7));
        assert_eq!(state.step, 2);
        // The page still builds in every state.
        let _ = state.update(ComposedInputsMsg::Toggle);
        let _ = state.update(ComposedInputsMsg::City("to".into()));
        assert!(!body(&state).is_empty());
    }
}
