//! The home screen: every example, grouped into sections. This table is the
//! one place that names the screens, their keys and their titles.

use krabik_ui_dsl::ui::{Align, Button, Column, ScrollView, Spacer, Text, Widget};

use crate::Msg;
use crate::common::{COLOR_TEXT, caption};
use crate::examples::ExampleMsg;
use crate::examples::dialog::DialogMsg;

/// What a catalog entry does when it is tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Opens the screen with this key. Its file is `examples/<key>.rs`, with
    /// dashes as underscores.
    Open(&'static str),
    /// Shows the system alert of `examples/dialog.rs`, which has no screen.
    Dialog,
}

/// One button on the home screen. Its label is also the title of the screen
/// it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub label: &'static str,
    pub action: Action,
}

const fn open(label: &'static str, key: &'static str) -> Entry {
    Entry {
        label,
        action: Action::Open(key),
    }
}

/// The sections of the home screen, in order.
pub const CATALOG: &[(&str, &[Entry])] = &[
    (
        "Text & layout",
        &[
            open("Text", "text"),
            open("Button", "button"),
            open("Container", "container"),
            open("Stack", "stack"),
            open("Text field", "text-field"),
            open("Layouts", "layouts"),
        ],
    ),
    (
        "Motion",
        &[
            open("Frames & opacity", "animations"),
            open("Decoration", "animation-decoration"),
            open("Enter & exit", "animation-enter-exit"),
            open("Curves & springs", "animation-curves"),
            open("Page transitions", "transitions"),
        ],
    ),
    (
        "Containers",
        &[
            open("View pager", "pager"),
            open("Tabs view", "tabs-view"),
            open("Bottom navigation", "bottom-navigation"),
            open("Toolbar", "toolbar"),
        ],
    ),
    (
        "Inputs",
        &[
            open("Switch", "switch"),
            open("Checkbox", "checkbox"),
            open("Radio buttons", "radio-buttons"),
            open("Radio group", "radio-group"),
            open("Date picker", "date-picker"),
            open("Tabs", "tabs"),
        ],
    ),
    (
        "Values",
        &[
            open("Slider", "slider"),
            open("Progress", "progress"),
            open("Spinner", "spinner"),
        ],
    ),
    (
        "Media & scrolling",
        &[open("Image", "image"), open("Scroll view", "scroll")],
    ),
    (
        "Lists",
        &[
            open("Windowed list", "list"),
            open("Recycled list", "recycled-list"),
            open("Pull to refresh", "refresh"),
        ],
    ),
    (
        "More widgets",
        &[
            open("Wrap & position", "layout-extras"),
            open("Display pieces", "pieces"),
            open("Composed inputs", "composed-inputs"),
            open("Grid", "grid"),
            open("Menus & choices", "menus"),
            open("List gestures", "list-gestures"),
            open("Gestures", "gestures"),
        ],
    ),
    ("Native code", &[open("Plugins", "plugins")]),
    (
        "Extras",
        &[
            open("Styling", "styling"),
            open("Environment", "environment"),
            open("Checklist", "checklist"),
            Entry {
                label: "Dialog",
                action: Action::Dialog,
            },
            open("Bottom sheet", "bottom-sheet"),
            open("Scaffold", "scaffold"),
            open("Async", "async"),
        ],
    ),
    (
        "The view! macro",
        &[
            open("view! basics", "macro-basics"),
            open("Loading states", "macro-states"),
        ],
    ),
];

/// The titles of the screens that are not in the catalog: the catalog
/// itself and the screens the Page transitions example pushes.
const OTHER_TITLES: [(&str, &str); 4] = [
    ("home", "Widgets"),
    ("transition-slide", "Slide"),
    ("transition-fade", "Fade"),
    ("transition-none", "Instant"),
];

/// The native navigation-bar title of a screen.
pub fn title(key: &str) -> &'static str {
    CATALOG
        .iter()
        .flat_map(|(_, entries)| entries.iter())
        .find(|entry| matches!(entry.action, Action::Open(open) if open == key))
        .map(|entry| entry.label)
        .or_else(|| {
            OTHER_TITLES
                .iter()
                .find(|(other, _)| *other == key)
                .map(|(_, title)| *title)
        })
        .unwrap_or("Krabik UI DSL")
}

/// A catalog button.
fn entry_button(entry: Entry) -> Button<Msg> {
    let message = match entry.action {
        Action::Open(key) => Msg::Open(key),
        Action::Dialog => Msg::Example(ExampleMsg::Dialog(DialogMsg::Open)),
    };
    Button::new(entry.label)
        .on_click(message)
        .width_percent(1.0)
}

/// The home screen.
pub fn home() -> Widget<Msg> {
    let mut column = Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Krabik UI DSL").size(30).bold().color(COLOR_TEXT))
        .child(caption(
            "Every screen here is a Rust tree drawn with real UIKit and Android widgets.",
        ))
        .child(
            Text::new("Open a widget to see it in isolation.")
                .size(16)
                .color(COLOR_TEXT),
        );

    for (section, entries) in CATALOG {
        column = column
            .child(Spacer::new().height(6))
            .child(Text::new(*section).size(18).bold().color(COLOR_TEXT));
        for entry in *entries {
            column = column.child(entry_button(*entry));
        }
    }

    ScrollView::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .child(column)
        .into()
}
