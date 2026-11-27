//! Styling: backgrounds, gradients, borders, radii, opacity and elevation,
//! and how a disabled control dims them. It has no state.

use krabik_ui_dsl::ui::{Button, Color, EdgeInsets, Gradient, Text, Widget};

use crate::common::{
    COLOR_ACCENT, COLOR_BLUE, COLOR_BORDER, COLOR_SURFACE, COLOR_TEXT, body, page,
};

/// The disabled button still has a message, to show that being disabled,
/// not a missing handler, is what greys it out. Nothing handles it.
#[derive(Clone, Debug, PartialEq)]
pub enum StylingMsg {
    Noop,
}

pub fn view() -> Widget<StylingMsg> {
    page(
        "Styling",
        "Backgrounds, gradients, borders, radii, opacity and elevation.",
        body![
            Text::new("Background & radius")
                .size(16)
                .color(0xFFFF_FFFF)
                .background(COLOR_BLUE)
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Text::new("Gradient")
                .size(16)
                .color(0xFFFF_FFFF)
                .gradient(Gradient::horizontal(COLOR_ACCENT, COLOR_BLUE))
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Text::new("Border")
                .size(16)
                .color(COLOR_TEXT)
                .background(Color::BACKGROUND)
                .border(2, COLOR_BORDER)
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Text::new("Opacity 60%")
                .size(16)
                .color(COLOR_TEXT)
                .background(COLOR_SURFACE)
                .opacity(0.6)
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Text::new("Elevation")
                .size(16)
                .color(COLOR_TEXT)
                .background(Color::BACKGROUND)
                .elevation(4)
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Button::new("Disabled action")
                .on_click(StylingMsg::Noop)
                .enabled(false)
                .color(0xFFFF_FFFF)
                .background(COLOR_ACCENT)
                .padding_each(EdgeInsets::symmetric(14, 10))
                .corner_radius(12),
            Text::new(
                "Disabled decoration dims its fill, border and shadow; native text dims itself."
            )
            .size(16)
            .color(COLOR_TEXT)
            .background(Color::BACKGROUND)
            .border(2, COLOR_BORDER)
            .elevation(4)
            .enabled(false)
            .padding_each(EdgeInsets::symmetric(14, 10))
            .corner_radius(12),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use krabik_ui_dsl::tree;

    #[test]
    fn the_page_contains_a_disabled_control() {
        let tree = tree::build(&view());
        assert!(
            tree::preorder(&tree)
                .into_iter()
                .any(|node| node.style.enabled == Some(false))
        );
    }
}
