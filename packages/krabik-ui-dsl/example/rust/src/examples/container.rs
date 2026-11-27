//! Container: a box around its content. With `on_tap` the whole box reacts,
//! not only a button inside it.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Align, Button, Column, Container, EdgeInsets, Row, Spacer, Text, Widget};

use crate::common::{COLOR_BORDER, COLOR_MUTED, COLOR_SURFACE, COLOR_TEXT, body, caption, page};

// State

/// What was tapped last, how often, and the state of the button inside the
/// card.
#[derive(Debug, Default)]
pub struct ContainerState {
    last: Option<&'static str>,
    taps: usize,
    muted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContainerMsg {
    /// A container was tapped.
    Tap(&'static str),
    /// The button inside the tappable card.
    Mute,
}

impl ContainerState {
    pub fn update(&mut self, msg: ContainerMsg) -> Command<ContainerMsg> {
        match msg {
            ContainerMsg::Tap(name) => {
                self.last = Some(name);
                self.taps += 1;
            }
            ContainerMsg::Mute => self.muted = !self.muted,
        }
        Command::none()
    }
}

// View

pub fn view(state: &ContainerState) -> Widget<ContainerMsg> {
    let last = match state.last {
        Some(name) => format!("Last tapped: {name} ({} taps)", state.taps),
        None => "Nothing tapped yet.".to_string(),
    };
    let mute = if state.muted { "Unmute" } else { "Mute" };
    page(
        "Container",
        "A box around its content. With on_tap the whole box reacts, not only a button in it.",
        body![
            Text::new(last).size(16).color(COLOR_TEXT),
            // A card: the tap lands anywhere on it, except on the button,
            // which keeps its own.
            Container::new()
                .padding(16)
                .background(COLOR_SURFACE)
                .corner_radius(12)
                .width_percent(1.0)
                .on_tap(ContainerMsg::Tap("Inbox"))
                .child(
                    Row::new()
                        .align_items(Align::Center)
                        .width_percent(1.0)
                        .child(
                            Column::new()
                                .spacing(4)
                                .child(Text::new("Inbox").size(18).bold().color(COLOR_TEXT))
                                .child(caption("Tap the card to open it")),
                        )
                        .child(Spacer::new())
                        .child(Button::new(mute).on_click(ContainerMsg::Mute)),
                ),
            // A row with nothing painted behind it is tappable all the same.
            Container::new()
                .padding_each(EdgeInsets::symmetric(0, 12))
                .width_percent(1.0)
                .on_tap(ContainerMsg::Tap("Archive"))
                .accessibility_label("Archive row")
                .child(
                    Row::new()
                        .width_percent(1.0)
                        .child(Text::new("Archive").size(16).color(COLOR_TEXT))
                        .child(Spacer::new())
                        .child(Text::new("›").size(16).color(COLOR_MUTED)),
                ),
            Container::new()
                .padding(16)
                .background(COLOR_SURFACE)
                .corner_radius(12)
                .width_percent(1.0)
                .on_tap(ContainerMsg::Tap("Disabled"))
                .enabled(false)
                .child(Text::new("Disabled card").size(16).color(COLOR_TEXT)),
            // Without on_tap it is only a box.
            Container::new()
                .padding(16)
                .border(1, COLOR_BORDER)
                .corner_radius(12)
                .width_percent(1.0)
                .child(caption("A plain container ignores taps.")),
        ],
    )
}
