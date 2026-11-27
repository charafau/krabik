//! Page transitions: each screen chooses the native transition used when it
//! is pushed. The transition itself is set in `ShowcaseApp::navigation`.

use krabik_ui_dsl::navigation::ScreenTransition;
use krabik_ui_dsl::ui::{Button, Text, Widget};

use crate::common::{COLOR_TEXT, body, caption, page};

/// The screens this example pushes, and how each one arrives.
pub const SCREENS: [(&str, ScreenTransition); 3] = [
    ("transition-slide", ScreenTransition::Slide),
    ("transition-fade", ScreenTransition::Fade),
    ("transition-none", ScreenTransition::None),
];

/// The transition a screen is pushed with: its own for the demo screens,
/// a slide for everything else.
pub fn transition(key: &str) -> ScreenTransition {
    SCREENS
        .iter()
        .find(|(screen, _)| *screen == key)
        .map_or(ScreenTransition::Slide, |(_, transition)| *transition)
}

/// The only thing this page does is open another screen. Pushing screens is
/// the app's job, so `ShowcaseApp::update` handles this message.
#[derive(Clone, Debug, PartialEq)]
pub enum TransitionsMsg {
    Open(&'static str),
}

/// The page with one button per transition.
pub fn view() -> Widget<TransitionsMsg> {
    page(
        "Page transitions",
        "Each screen chooses the native transition used when it is pushed.",
        body![
            Button::new("Push with slide")
                .on_click(TransitionsMsg::Open("transition-slide"))
                .width_percent(1.0),
            Button::new("Push with fade")
                .on_click(TransitionsMsg::Open("transition-fade"))
                .width_percent(1.0),
            Button::new("Push with no animation")
                .on_click(TransitionsMsg::Open("transition-none"))
                .width_percent(1.0),
            caption("Go back after each push to compare another style."),
            caption("Pop reverses the same native transition."),
        ],
    )
}

/// The screen a button pushes; `key` says which transition it was pushed with.
pub fn demo<M: 'static>(key: &str) -> Widget<M> {
    let (title, detail) = match key {
        "transition-fade" => ("Fade", "Pushed with a cross-fade transition."),
        "transition-none" => ("Instant", "Pushed with no animation."),
        _ => ("Slide", "Pushed with the native slide transition."),
    };
    page(
        title,
        "This page demonstrates one native navigation transition.",
        body![
            Text::new(detail).size(18).color(COLOR_TEXT),
            caption("Use the native Back button to return and try another style."),
        ],
    )
}
