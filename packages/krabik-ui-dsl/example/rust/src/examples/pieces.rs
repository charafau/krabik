//! Display pieces: cards, tiles, avatars, badges, chips and button looks,
//! assembled from containers.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Avatar, Badge, Button, Card, Chip, Color, Column, Divider, Icon, IconButton, Image,
    ListTile, Row, Switch, Text, Widget, Wrap,
};

use crate::common::{COLOR_ACCENT, caption, page};

fn tags() -> Vec<String> {
    ["draft", "urgent", "work"].map(str::to_owned).to_vec()
}

// State

#[derive(Debug)]
pub struct PiecesState {
    wifi: bool,
    /// How often a list tile was tapped.
    wifi_opened: u32,
    unread: usize,
    tags: Vec<String>,
    /// How often one of the buttons was pressed.
    shares: u32,
}

impl Default for PiecesState {
    fn default() -> Self {
        Self {
            wifi: true,
            wifi_opened: 0,
            unread: 3,
            tags: tags(),
            shares: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PiecesMsg {
    Wifi(bool),
    OpenWifi,
    Unread,
    ClearUnread,
    RemoveTag(String),
    ResetTags,
    Share,
}

impl PiecesState {
    pub fn update(&mut self, msg: PiecesMsg) -> Command<PiecesMsg> {
        match msg {
            PiecesMsg::Wifi(on) => self.wifi = on,
            PiecesMsg::OpenWifi => self.wifi_opened += 1,
            PiecesMsg::Unread => self.unread += 1,
            PiecesMsg::ClearUnread => self.unread = 0,
            PiecesMsg::RemoveTag(tag) => self.tags.retain(|other| *other != tag),
            PiecesMsg::ResetTags => self.tags = tags(),
            PiecesMsg::Share => self.shares += 1,
        }
        Command::none()
    }
}

// View

pub fn view(state: &PiecesState) -> Widget<PiecesMsg> {
    page(
        "Display pieces",
        "Cards, tiles, avatars, badges, chips and button looks, assembled from containers.",
        body(state),
    )
}

fn body(state: &PiecesState) -> Vec<Widget<PiecesMsg>> {
    let mut tags = Wrap::new().spacing(8).run_spacing(8).width_percent(1.0);
    for tag in &state.tags {
        tags = tags.child(
            Chip::new(tag.clone())
                .on_delete(PiecesMsg::RemoveTag(tag.clone()))
                .key(tag.clone()),
        );
    }
    vec![
        Card::new()
            .width_percent(1.0)
            .spacing(4)
            .child(Text::new("A card").bold())
            .child(caption("A raised surface around related content."))
            .into(),
        Column::new()
            .width_percent(1.0)
            .child(
                ListTile::new("Wi-Fi")
                    .subtitle(if state.wifi { "Home network" } else { "Off" })
                    .leading(Avatar::initials("W").radius(18))
                    .trailing(
                        Switch::new(state.wifi)
                            .on_toggle(PiecesMsg::Wifi)
                            .accessibility_label("Wi-Fi switch"),
                    )
                    .on_tap(PiecesMsg::OpenWifi),
            )
            .child(Divider::new().indent(16))
            .child(
                ListTile::new("About")
                    .trailing(Image::icon(Icon::chevron_right()).tint(Color::SECONDARY_TEXT))
                    .on_tap(PiecesMsg::OpenWifi),
            )
            .into(),
        Text::new(format!("Tile taps: {}", state.wifi_opened))
            .color(COLOR_ACCENT)
            .into(),
        Row::new()
            .spacing(24)
            .align_items(Align::Center)
            .child(Avatar::initials("RW"))
            .child(
                Avatar::initials("K")
                    .radius(28)
                    .background(COLOR_ACCENT)
                    .color(0xFFFF_FFFF),
            )
            .child(
                Badge::new(
                    Image::icon(Icon::search())
                        .size(28)
                        .accessibility_label("Unread icon"),
                )
                .count(state.unread),
            )
            .child(Badge::new(Avatar::initials("D").radius(18)).dot(state.unread > 0))
            .into(),
        Row::new()
            .spacing(12)
            .child(Button::outlined("Add unread").on_click(PiecesMsg::Unread))
            .child(Button::new("Clear").on_click(PiecesMsg::ClearUnread))
            .into(),
        Text::new(format!("Unread: {}", state.unread))
            .color(COLOR_ACCENT)
            .into(),
        tags.into(),
        Button::new("Reset tags")
            .on_click(PiecesMsg::ResetTags)
            .into(),
        Row::new()
            .spacing(12)
            .align_items(Align::Center)
            .child(IconButton::new(Icon::add(), "Share item").on_tap(PiecesMsg::Share))
            .child(
                IconButton::new(Icon::search(), "Find")
                    .text("Find")
                    .tint(COLOR_ACCENT)
                    .on_tap(PiecesMsg::Share),
            )
            .child(Button::filled("Filled").on_click(PiecesMsg::Share))
            .into(),
        Text::new(format!("Button taps: {}", state.shares))
            .color(COLOR_ACCENT)
            .into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deleted_tag_goes_and_reset_brings_it_back() {
        let mut state = PiecesState::default();
        let _ = state.update(PiecesMsg::RemoveTag("urgent".into()));
        assert_eq!(state.tags, ["draft", "work"]);
        let _ = state.update(PiecesMsg::ResetTags);
        assert_eq!(state.tags, tags());
    }
}
