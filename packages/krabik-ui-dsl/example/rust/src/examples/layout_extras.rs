//! Wrap & position: wrapping rows, children held at a stack's edges, size
//! limits, icons and long presses.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Button, Chip, Color, Container, Icon, Image, Inset, Justify, Row, Stack, Text,
    TextAlign, Widget, Wrap,
};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, caption, heading, page};

const LANGUAGES: [&str; 6] = ["Rust", "Kotlin", "Swift", "Dart", "TypeScript", "Go"];

// State

#[derive(Debug)]
pub struct LayoutExtrasState {
    /// Which language chips are picked.
    languages: [bool; 6],
    taps: u32,
    holds: u32,
}

impl Default for LayoutExtrasState {
    fn default() -> Self {
        Self {
            languages: [true, false, false, false, false, false],
            taps: 0,
            holds: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutExtrasMsg {
    Language(usize),
    Tapped,
    Held,
}

impl LayoutExtrasState {
    pub fn update(&mut self, msg: LayoutExtrasMsg) -> Command<LayoutExtrasMsg> {
        match msg {
            LayoutExtrasMsg::Language(index) => self.languages[index] = !self.languages[index],
            LayoutExtrasMsg::Tapped => self.taps += 1,
            LayoutExtrasMsg::Held => self.holds += 1,
        }
        Command::none()
    }
}

// View

pub fn view(state: &LayoutExtrasState) -> Widget<LayoutExtrasMsg> {
    page(
        "Wrap & position",
        "Wrapping rows, children held at a stack's edges, size limits, icons and long presses.",
        body(state),
    )
}

fn body(state: &LayoutExtrasState) -> Vec<Widget<LayoutExtrasMsg>> {
    let box_of = |color: u32| {
        Container::new()
            .width(48)
            .height(32)
            .background(color)
            .corner_radius(6)
    };
    let spread = |justify| {
        Row::new()
            .width_percent(1.0)
            .padding(8)
            .background(COLOR_SURFACE)
            .corner_radius(8)
            .justify_content(justify)
            .child(box_of(0xFF15_65C0))
            .child(box_of(0xFFF9_A825))
            .child(box_of(0xFF6A_1B9A))
    };
    let mut wrap = Wrap::new().spacing(8).run_spacing(8).width_percent(1.0);
    for (index, language) in LANGUAGES.into_iter().enumerate() {
        wrap = wrap.child(
            Chip::new(language)
                .selected(state.languages[index])
                .on_tap(LayoutExtrasMsg::Language(index))
                .accessibility_label(format!("Language {language}")),
        );
    }
    let picked = LANGUAGES
        .into_iter()
        .zip(state.languages)
        .filter_map(|(language, on)| on.then_some(language))
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        heading::<LayoutExtrasMsg>("Wrap").into(),
        wrap.into(),
        caption(&format!("Picked: {picked}")).into(),
        heading::<LayoutExtrasMsg>("Positioned").into(),
        Stack::new()
            .width(220)
            .height(110)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .accessibility_label("Positioned stack")
            .child(
                Text::new("NEW")
                    .size(12)
                    .bold()
                    .color(Color::fixed(0xFFFF_FFFF))
                    .padding(4)
                    .background(0xFFD3_2F2F)
                    .corner_radius(6)
                    .positioned(Inset::new().top(8).right(8)),
            )
            .child(
                Text::new("Held at the bottom edge")
                    .size(13)
                    .text_align(TextAlign::Center)
                    .padding(6)
                    .background(0x3321_96F3)
                    .positioned(Inset::new().left(0).right(0).bottom(0)),
            )
            .into(),
        heading::<LayoutExtrasMsg>("Minimum and maximum").into(),
        Button::outlined("At least 220 wide")
            .min_width(220)
            .on_click(LayoutExtrasMsg::Tapped)
            .into(),
        Text::new("This text may be at most 160 points wide, so it wraps early.")
            .max_width(160)
            .background(COLOR_SURFACE)
            .accessibility_label("Narrow text")
            .into(),
        heading::<LayoutExtrasMsg>("Space around, space evenly").into(),
        spread(Justify::SpaceAround)
            .accessibility_label("Space around")
            .into(),
        spread(Justify::SpaceEvenly)
            .accessibility_label("Space evenly")
            .into(),
        heading::<LayoutExtrasMsg>("Icons").into(),
        Row::new()
            .spacing(16)
            .align_items(Align::Center)
            .child(Image::icon(Icon::add()).accessibility_label("Add icon"))
            .child(Image::icon(Icon::search()).tint(COLOR_ACCENT))
            .child(Image::icon(Icon::check()).tint(0xFF2E_7D32).size(32))
            .child(Image::icon(Icon::close()).tint(0xFFD3_2F2F).size(16))
            .child(Image::icon(Icon::chevron_right()))
            .child(Image::icon(Icon::more()))
            .child(
                Image::icon(Icon::new().shared("no-such-icon")).accessibility_label("Missing icon"),
            )
            .into(),
        caption("The last icon names nothing, so it shows nothing.").into(),
        heading::<LayoutExtrasMsg>("Long press").into(),
        Container::new()
            .padding(16)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .on_tap(LayoutExtrasMsg::Tapped)
            .on_long_press(LayoutExtrasMsg::Held)
            .accessibility_label("Press target")
            .child(Text::new("Tap me, or press and hold"))
            .into(),
        Text::new(format!("Taps: {} · Holds: {}", state.taps, state.holds))
            .color(COLOR_ACCENT)
            .into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chip_toggles_its_language() {
        let mut state = LayoutExtrasState::default();
        let _ = state.update(LayoutExtrasMsg::Language(2));
        assert!(state.languages[2]);
        let _ = state.update(LayoutExtrasMsg::Language(2));
        assert!(!state.languages[2]);
    }
}
