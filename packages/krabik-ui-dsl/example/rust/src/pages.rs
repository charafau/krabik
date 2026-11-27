//! One page per widget for the showcase app.

use krabik_ui_dsl::app::Component;
use krabik_ui_dsl::navigation::{BottomNavItem, BottomNavigation};
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::scaffold::{Drawer, DrawerItem, Fab, Scaffold, Snackbar};
use krabik_ui_dsl::ui::{
    Align, AnimationCurve, Appearance, Button, Checkbox, Color, ColorScheme, Column, Container,
    DatePicker, DatePickerMode, DateValue, EdgeInsets, Font, FontWeight, Gradient, Icon, Image,
    ImageScale, ImageSource, Justify, List, Pager, ProgressIndicator, RadioButton, RadioGroup, Row,
    ScrollView, Slider, Spacer, Span, Switch, TabBar, Tabs, TabsView, Text, TextAlign, TextField,
    TimeValue, Widget, Wrap,
};

use krabik_ui_dsl::ui::Stack;

use crate::{Msg, RefreshTarget, ShowcaseApp};

pub(crate) const COLOR_TEXT: Color = Color::adaptive(0xFF20_2125, 0xFFE8_EAED);
pub(crate) const COLOR_MUTED: Color = Color::adaptive(0xFF66_6666, 0xFFA0_A4A8);
pub(crate) const COLOR_SURFACE: Color = Color::adaptive(0xFFF4_F4F4, 0xFF2A_2B2E);
pub(crate) const COLOR_DONE: Color = Color::adaptive(0xFFE6_F4EA, 0xFF1E_3A2A);
pub(crate) const COLOR_ACCENT: Color = Color::adaptive(0xFF00_897B, 0xFF4D_B6AC);
/// A font file bundled with both platform apps (Pacifico, SIL Open Font
/// License; see `Pacifico-OFL.txt`).
const FONT_SCRIPT: &str = "Pacifico-Regular.ttf";
const COLOR_BLUE: Color = Color::fixed(0xFF15_65C0);
const COLOR_AMBER: Color = Color::fixed(0xFFF9_A825);
const COLOR_PURPLE: Color = Color::fixed(0xFF6A_1B9A);
/// The two tints alternate rows use.
const COLOR_WARM: Color = Color::adaptive(0xFFFF_F3E0, 0xFF4A_3520);
const COLOR_COOL: Color = Color::adaptive(0xFFE3_F2FD, 0xFF17_324D);
const COLOR_BORDER: Color = Color::adaptive(0xFFDD_DDDD, 0xFF44_474A);

/// A muted secondary line of copy.
pub(crate) fn caption<M>(text: &str) -> Text<M> {
    Text::new(text).size(14).color(COLOR_MUTED)
}

/// Wraps page content in the standard scrolling frame.
macro_rules! body {
    ($($item:expr),* $(,)?) => {
        vec![$($item.into()),*]
    };
}

fn page(title: &str, subtitle: &str, body: Vec<Widget<Msg>>) -> Widget<Msg> {
    let mut column = Column::new()
        .padding(24)
        .spacing(14)
        .width_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new(title).size(28).bold().color(COLOR_TEXT))
        .child(caption(subtitle));

    for child in body {
        column = column.child(child);
    }

    ScrollView::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .child(column)
        .into()
}

/// Maps a `page:*` action to a stable screen key.
pub(crate) fn screen_key(action: &str) -> Option<&'static str> {
    Some(match action.strip_prefix("page:")? {
        "home" => "home",
        "text" => "text",
        "button" => "button",
        "container" => "container",
        "stack" => "stack",
        "text-field" => "text-field",
        "switch" => "switch",
        "checkbox" => "checkbox",
        "radio-buttons" => "radio-buttons",
        "radio-group" => "radio-group",
        "date-picker" => "date-picker",
        "tabs" => "tabs",
        "animations" => "animations",
        "animation-decoration" => "animation-decoration",
        "animation-enter-exit" => "animation-enter-exit",
        "animation-curves" => "animation-curves",
        "transitions" => "transitions",
        "transition-slide" => "transition-slide",
        "transition-fade" => "transition-fade",
        "transition-none" => "transition-none",
        "bottom-sheet" => "bottom-sheet",
        "scaffold" => "scaffold",
        "async" => "async",
        "pager" => "pager",
        "tabs-view" => "tabs-view",
        "bottom-navigation" => "bottom-navigation",
        "toolbar" => "toolbar",
        "slider" => "slider",
        "layout-extras" => "layout-extras",
        "pieces" => "pieces",
        "composed-inputs" => "composed-inputs",
        "grid" => "grid",
        "menus" => "menus",
        "plugins" => "plugins",
        "list-gestures" => "list-gestures",
        "gestures" => "gestures",
        "progress" => "progress",
        "spinner" => "spinner",
        "image" => "image",
        "scroll" => "scroll",
        "list" => "list",
        "recycled-list" => "recycled-list",
        "refresh" => "refresh",
        "layouts" => "layouts",
        "styling" => "styling",
        "environment" => "environment",
        "checklist" => "checklist",
        _ => return None,
    })
}

/// The native navigation-bar title for one screen.
pub(crate) fn title(key: &str) -> &'static str {
    match key {
        "home" => "Widgets",
        "text" => "Text",
        "button" => "Button",
        "container" => "Container",
        "stack" => "Stack",
        "text-field" => "Text field",
        "switch" => "Switch",
        "checkbox" => "Checkbox",
        "radio-buttons" => "Radio buttons",
        "radio-group" => "Radio group",
        "date-picker" => "Date picker",
        "tabs" => "Tabs",
        "animations" => "Frames & opacity",
        "animation-decoration" => "Decoration",
        "animation-enter-exit" => "Enter & exit",
        "animation-curves" => "Curves & springs",
        "transitions" => "Page transitions",
        "transition-slide" => "Slide",
        "transition-fade" => "Fade",
        "transition-none" => "Instant",
        "bottom-sheet" => "Bottom sheet",
        "scaffold" => "Scaffold",
        "async" => "Async",
        "pager" => "View pager",
        "tabs-view" => "Tabs view",
        "bottom-navigation" => "Bottom navigation",
        "toolbar" => "Toolbar",
        "slider" => "Slider",
        "layout-extras" => "Wrap & position",
        "pieces" => "Display pieces",
        "composed-inputs" => "Composed inputs",
        "grid" => "Grid",
        "menus" => "Menus & choices",
        "plugins" => "Plugins",
        "list-gestures" => "List gestures",
        "gestures" => "Gestures",
        "progress" => "Progress",
        "spinner" => "Spinner",
        "image" => "Image",
        "scroll" => "Scroll view",
        "list" => "Windowed list",
        "recycled-list" => "Recycled list",
        "refresh" => "Pull to refresh",
        "layouts" => "Layouts",
        "styling" => "Styling",
        "environment" => "Environment",
        "checklist" => "Checklist",
        _ => "Krabik UI DSL",
    }
}

/// Builds the content for one navigation screen.
pub(crate) fn screen(app: &ShowcaseApp, key: &str) -> Option<Widget<Msg>> {
    Some(match key {
        "home" => home(),
        "text" => text_page(),
        "button" => button_page(app),
        "container" => container_page(app),
        "stack" => stack_page(),
        "text-field" => text_field_page(app),
        "switch" => switch_page(app),
        "checkbox" => checkbox_page(app),
        "radio-buttons" => radio_buttons_page(app),
        "radio-group" => radio_group_page(app),
        "date-picker" => date_picker_page(app),
        "tabs" => tabs_page(app),
        "animations" => animations_page(app),
        "animation-decoration" => animation_decoration_page(app),
        "animation-enter-exit" => animation_enter_exit_page(app),
        "animation-curves" => animation_curves_page(app),
        "transitions" => page_transitions_page(),
        "transition-slide" => transition_demo_page("transition-slide"),
        "transition-fade" => transition_demo_page("transition-fade"),
        "transition-none" => transition_demo_page("transition-none"),
        "bottom-sheet" => bottom_sheet_page(app),
        "scaffold" => scaffold_page(app),
        "async" => async_page(app),
        "pager" => pager_page(app),
        "tabs-view" => tabs_view_page(app),
        "bottom-navigation" => bottom_navigation_page(app),
        "toolbar" => toolbar_page(app),
        "slider" => slider_page(app),
        "grid" => app.widgets.grid().map(Msg::Widgets),
        "list-gestures" => app.widgets.list_gestures().map(Msg::Widgets),
        "plugins" => plugins_page(app),
        "layout-extras" | "pieces" | "composed-inputs" | "menus" | "gestures" => {
            widgets_page(app, key)?
        }
        "progress" => progress_page(app),
        "spinner" => spinner_page(),
        "image" => image_page(),
        "scroll" => scroll_page(),
        "list" => list_page(app),
        "recycled-list" => recycled_list_page(app),
        "refresh" => refresh_page(app),
        "layouts" => layouts_page(),
        "styling" => styling_page(),
        "environment" => environment_page(app),
        "checklist" => app.checklist.view().map(Msg::Checklist),
        _ => return None,
    })
}

/// A catalog entry: `page:<key>` opens that screen, anything else is the
/// dialog entry.
fn page_button(label: &'static str, action: &'static str) -> Button<Msg> {
    let message = match screen_key(action) {
        Some(key) => Msg::Open(key),
        None => Msg::OpenDialog,
    };
    Button::new(label).on_click(message).width_percent(1.0)
}

pub(crate) fn home() -> Widget<Msg> {
    let catalog: [(&str, &[(&str, &str)]); 10] = [
        (
            "Text & layout",
            &[
                ("Text", "page:text"),
                ("Button", "page:button"),
                ("Container", "page:container"),
                ("Stack", "page:stack"),
                ("Text field", "page:text-field"),
                ("Layouts", "page:layouts"),
            ],
        ),
        (
            "Motion",
            &[
                ("Frames & opacity", "page:animations"),
                ("Decoration", "page:animation-decoration"),
                ("Enter & exit", "page:animation-enter-exit"),
                ("Curves & springs", "page:animation-curves"),
                ("Page transitions", "page:transitions"),
            ],
        ),
        (
            "Containers",
            &[
                ("View pager", "page:pager"),
                ("Tabs view", "page:tabs-view"),
                ("Bottom navigation", "page:bottom-navigation"),
                ("Toolbar", "page:toolbar"),
            ],
        ),
        (
            "Inputs",
            &[
                ("Switch", "page:switch"),
                ("Checkbox", "page:checkbox"),
                ("Radio buttons", "page:radio-buttons"),
                ("Radio group", "page:radio-group"),
                ("Date picker", "page:date-picker"),
                ("Tabs", "page:tabs"),
            ],
        ),
        (
            "Values",
            &[
                ("Slider", "page:slider"),
                ("Progress", "page:progress"),
                ("Spinner", "page:spinner"),
            ],
        ),
        (
            "Media & scrolling",
            &[("Image", "page:image"), ("Scroll view", "page:scroll")],
        ),
        (
            "Lists",
            &[
                ("Windowed list", "page:list"),
                ("Recycled list", "page:recycled-list"),
                ("Pull to refresh", "page:refresh"),
            ],
        ),
        (
            "More widgets",
            &[
                ("Wrap & position", "page:layout-extras"),
                ("Display pieces", "page:pieces"),
                ("Composed inputs", "page:composed-inputs"),
                ("Grid", "page:grid"),
                ("Menus & choices", "page:menus"),
                ("List gestures", "page:list-gestures"),
                ("Gestures", "page:gestures"),
            ],
        ),
        ("Native code", &[("Plugins", "page:plugins")]),
        (
            "Extras",
            &[
                ("Styling", "page:styling"),
                ("Environment", "page:environment"),
                ("Checklist", "page:checklist"),
                ("Dialog", "dialog:open"),
                ("Bottom sheet", "page:bottom-sheet"),
                ("Scaffold", "page:scaffold"),
                ("Async", "page:async"),
            ],
        ),
    ];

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

    for (section, pages) in catalog {
        column = column
            .child(Spacer::new().height(6))
            .child(Text::new(section).size(18).bold().color(COLOR_TEXT));
        for &(label, action) in pages {
            column = column.child(page_button(label, action));
        }
    }

    ScrollView::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .child(column)
        .into()
}

/// A page of `widgets_demo` in the standard scrolling frame.
fn widgets_page(app: &ShowcaseApp, key: &str) -> Option<Widget<Msg>> {
    let (title, subtitle) = match key {
        "layout-extras" => (
            "Wrap & position",
            "Wrapping rows, children held at a stack's edges, size limits, icons and long presses.",
        ),
        "pieces" => (
            "Display pieces",
            "Cards, tiles, avatars, badges, chips and button looks, assembled from containers.",
        ),
        "gestures" => (
            "Gestures",
            "Double taps, drags and pinches on a container; the application moves and sizes what is under the finger.",
        ),
        "menus" => (
            "Menus & choices",
            "The platform's popup menu on a button or any container, a dropdown and a segmented control.",
        ),
        _ => (
            "Composed inputs",
            "Controls assembled from fields, icons and buttons; their state is the application's.",
        ),
    };
    let body = app
        .widgets
        .body(key)?
        .into_iter()
        .map(|element| element.map(Msg::Widgets))
        .collect();
    Some(page(title, subtitle, body))
}

/// The plugins page: rating, web view, video and permissions.
fn plugins_page(app: &ShowcaseApp) -> Widget<Msg> {
    let body = app
        .plugins
        .body()
        .into_iter()
        .map(|element| element.map(Msg::Plugins))
        .collect();
    page(
        "Plugins",
        "Crates that bring native code: views drawn by Kotlin and Swift, and calls into the platform.",
        body,
    )
}

fn text_page() -> Widget<Msg> {
    page(
        "Text",
        "Sizes, weights, styles, spacing, colors, alignment and truncation.",
        body![
            Text::new("Display 34 / bold")
                .size(34)
                .bold()
                .color(COLOR_TEXT),
            Text::new("Heading 24 / bold")
                .size(24)
                .bold()
                .color(COLOR_BLUE),
            Text::new("Title 20").size(20).color(COLOR_TEXT),
            Text::new("Body 16 — the quick brown fox jumps over the lazy dog.")
                .size(16)
                .color(COLOR_TEXT),
            Text::new("Caption 12 / muted").size(12).color(COLOR_MUTED),
            Text::new("Accent 16 / teal").size(16).color(COLOR_ACCENT),
            Text::new("Thin 100")
                .size(18)
                .weight(FontWeight::Thin)
                .color(COLOR_TEXT),
            Text::new("Light 300")
                .size(18)
                .weight(FontWeight::Light)
                .color(COLOR_TEXT),
            Text::new("Medium 500")
                .size(18)
                .weight(FontWeight::Medium)
                .color(COLOR_TEXT),
            Text::new("Semi-bold 600")
                .size(18)
                .weight(FontWeight::SemiBold)
                .color(COLOR_TEXT),
            Text::new("Black 900")
                .size(18)
                .weight(FontWeight::Black)
                .color(COLOR_TEXT),
            Text::new("Italic").size(16).italic().color(COLOR_TEXT),
            Text::new("Bold italic")
                .size(16)
                .bold()
                .italic()
                .color(COLOR_TEXT),
            Text::new("Underlined")
                .size(16)
                .underline()
                .color(COLOR_BLUE),
            Text::new("Struck through")
                .size(16)
                .strikethrough()
                .color(COLOR_MUTED),
            Text::new("LETTER SPACING 2")
                .size(12)
                .letter_spacing(2)
                .color(COLOR_MUTED),
            Text::rich([
                Span::new("Rich text: "),
                Span::new("bold").bold(),
                Span::new(", "),
                Span::new("italic").italic(),
                Span::new(", "),
                Span::new("teal").color(COLOR_ACCENT),
                Span::new(", "),
                Span::new("underlined").underline(),
                Span::new(" and "),
                Span::new("large").size(24),
                Span::new("."),
            ])
            .size(16)
            .color(COLOR_TEXT)
            .width_percent(1.0),
            Text::rich([
                Span::new("Was "),
                Span::new("19.99").strikethrough().color(COLOR_MUTED),
                Span::new(" now "),
                Span::new("12.50")
                    .weight(FontWeight::Black)
                    .color(COLOR_BLUE),
            ])
            .size(16)
            .color(COLOR_TEXT),
            Text::new("A font from a file")
                .size(24)
                .font(Font::asset(FONT_SCRIPT))
                .color(COLOR_TEXT),
            Text::rich([
                Span::new("One word in "),
                Span::new("another").font(Font::asset(FONT_SCRIPT)).size(20),
                Span::new(" font."),
            ])
            .size(16)
            .color(COLOR_TEXT),
            Text::new("A missing font file falls back")
                .size(16)
                .font(Font::asset("no-such-font.ttf"))
                .color(COLOR_TEXT),
            Text::new("One line, 40 high")
                .size(16)
                .line_height(40)
                .color(COLOR_TEXT)
                .background(COLOR_SURFACE),
            Text::new(
                "Line height 28: this paragraph wraps onto several lines, and every one of them \
                 is twenty-eight points tall.",
            )
            .size(16)
            .line_height(28)
            .color(COLOR_TEXT)
            .background(COLOR_SURFACE)
            .width_percent(1.0),
            Text::new("Centered text")
                .size(16)
                .text_align(TextAlign::Center)
                .width_percent(1.0),
            Text::new(
                "This long paragraph is limited to two lines and truncated with an ellipsis when \
                 it does not fit.",
            )
            .size(16)
            .max_lines(2)
            .ellipsis()
            .width_percent(1.0),
        ],
    )
}

fn button_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Button",
        "Clicks dispatch typed events; disabled buttons ignore input.",
        body![
            Text::new(format!("Taps: {}", app.taps))
                .size(20)
                .color(COLOR_TEXT),
            Button::new("Add one").on_click(Msg::Tap),
            Button::new("Reset").on_click(Msg::ResetTaps),
            Button::new("Disabled").enabled(false),
            Button::new("In a font from a file")
                .font(Font::asset(FONT_SCRIPT))
                .on_click(Msg::Tap),
        ],
    )
}

fn container_page(app: &ShowcaseApp) -> Widget<Msg> {
    let last = match app.container_last {
        Some(name) => format!("Last tapped: {name} ({} taps)", app.container_taps),
        None => "Nothing tapped yet.".to_string(),
    };
    let mute = if app.container_muted {
        "Unmute"
    } else {
        "Mute"
    };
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
                .on_tap(Msg::ContainerTap("Inbox"))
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
                        .child(Button::new(mute).on_click(Msg::ContainerMute)),
                ),
            // A row with nothing painted behind it is tappable all the same.
            Container::new()
                .padding_each(EdgeInsets::symmetric(0, 12))
                .width_percent(1.0)
                .on_tap(Msg::ContainerTap("Archive"))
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
                .on_tap(Msg::ContainerTap("Disabled"))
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

fn stack_page() -> Widget<Msg> {
    const WHITE: Color = Color::fixed(0xFFFF_FFFF);
    page(
        "Stack",
        "Children lie on top of each other, the first at the back.",
        body![
            // Every child fills the stack: an image, and over it a column
            // that pushes its caption to the bottom.
            Stack::new()
                .width_percent(1.0)
                .height(180)
                .corner_radius(16)
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .scale(ImageScale::Fill)
                        .accessibility_label("Sunrise backdrop"),
                )
                .child(
                    Column::new().padding(14).child(Spacer::new()).child(
                        Text::new("Caption over the art")
                            .size(18)
                            .bold()
                            .color(WHITE)
                    ),
                ),
            caption("An SVG fills the stack; the caption is the stack's second child."),
            // With an alignment the children keep their own size.
            Stack::new()
                .width_percent(1.0)
                .height(120)
                .background(COLOR_SURFACE)
                .corner_radius(16)
                .align_items(Align::Center)
                .child(
                    Spacer::new()
                        .width(96)
                        .height(96)
                        .background(COLOR_ACCENT)
                        .corner_radius(48),
                )
                .child(Text::new("Centered").size(16).bold().color(WHITE)),
            caption("align_items(Center) places both children in the middle."),
        ],
    )
}

fn text_field_page(app: &ShowcaseApp) -> Widget<Msg> {
    let submitted = if app.submitted.is_empty() {
        "Press return to submit.".to_string()
    } else {
        format!("Submitted: {}", app.submitted)
    };
    page(
        "Text field",
        "Every keystroke updates the controlled value; return submits it.",
        body![
            TextField::new(app.name.clone())
                .placeholder("Type your name")
                .on_change(Msg::Name)
                .on_submit(Msg::SubmitName)
                .accessibility_label("Name")
                .width_percent(1.0),
            Text::new(format!("Value: {}", app.name))
                .size(16)
                .color(COLOR_TEXT),
            caption(&submitted),
        ],
    )
}

fn switch_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Switch",
        "Booleans are simple: the app stores the state and the switch reflects it.",
        body![
            Row::new()
                .width_percent(1.0)
                .align_items(Align::Center)
                .child(Text::new("Notifications").size(18).color(COLOR_TEXT))
                .child(Spacer::new())
                .child(
                    Switch::new(app.notifications)
                        .on_toggle(Msg::Notifications)
                        .accessibility_label("Notifications"),
                ),
            if app.notifications {
                Text::new("Notifications are on.")
                    .size(16)
                    .color(COLOR_ACCENT)
            } else {
                Text::new("Notifications are off.")
                    .size(16)
                    .color(COLOR_MUTED)
            },
        ],
    )
}

fn checkbox_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Checkbox",
        "Independent checkboxes, each with its own toggle action.",
        body![
            Checkbox::new("Wi-Fi", app.wifi)
                .on_toggle(Msg::Wifi)
                .accessibility_label("Wi-Fi"),
            caption(if app.wifi {
                "Wi-Fi is on."
            } else {
                "Wi-Fi is off."
            }),
            Checkbox::new("Bluetooth", app.bluetooth)
                .on_toggle(Msg::Bluetooth)
                .accessibility_label("Bluetooth"),
            caption(if app.bluetooth {
                "Bluetooth is on."
            } else {
                "Bluetooth is off."
            }),
        ],
    )
}

fn radio_buttons_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Radio buttons",
        "These are independent controls: the application owns the mutual exclusion.",
        body![
            RadioButton::new("Small", app.radio_choice == 0).on_toggle(|_| Msg::Radio(0)),
            RadioButton::new("Medium", app.radio_choice == 1).on_toggle(|_| Msg::Radio(1)),
            RadioButton::new("Large", app.radio_choice == 2).on_toggle(|_| Msg::Radio(2)),
            caption(&format!(
                "Selected: {}",
                ["Small", "Medium", "Large"][app.radio_choice]
            )),
        ],
    )
}

fn radio_group_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Radio group",
        "The group owns the selection and reports the chosen index with one event.",
        body![
            RadioGroup::new(["Small", "Medium", "Large"])
                .selected(app.size_choice)
                .on_select(Msg::Size)
                .accessibility_label("Size")
                .width_percent(1.0),
            caption(&format!(
                "Selected: {}",
                ["Small", "Medium", "Large"][app.size_choice]
            )),
        ],
    )
}

/// The system alert shown by the "Dialog" entry.
pub(crate) fn dialog() -> Dialog<Msg> {
    Dialog::new("Delete task?")
        .message("This cannot be undone.")
        .cancel("Cancel", Msg::CloseDialog)
        .destructive("Delete", Msg::CloseDialog)
}

/// An alert with more choices than an alert has button slots. Android
/// stacks them as a list; iOS stacks its buttons by itself.
pub(crate) fn choices() -> Dialog<Msg> {
    Dialog::new("Choose a label")
        .message("Every choice is offered, in this order.")
        .button("Red", Msg::Choose("Red"))
        .button("Green", Msg::Choose("Green"))
        .button("Blue", Msg::Choose("Blue"))
        .button("Yellow", Msg::Choose("Yellow"))
        .cancel("Cancel", Msg::CloseChoices)
}

/// The content of the native bottom sheet. "More filters" adds rows, and
/// the sheet grows to fit them.
pub(crate) fn sheet(app: &ShowcaseApp) -> BottomSheet<Msg> {
    let mut sheet = BottomSheet::new()
        .on_dismiss(Msg::CloseSheet)
        .child(Text::new("Filters").size(20).bold().color(COLOR_TEXT))
        .child(
            Text::new("The native sheet provides the surface, drag handle and dismissal.")
                .size(15)
                .color(COLOR_MUTED),
        )
        .child(
            Button::new(if app.sheet_more {
                "Fewer filters"
            } else {
                "More filters"
            })
            .on_click(Msg::SheetMore),
        );
    if app.sheet_more {
        for filter in ["Unread only", "With attachments", "From this week"] {
            sheet = sheet.child(Text::new(filter).size(16).color(COLOR_TEXT));
        }
    }
    sheet.child(Button::new("Close").on_click(Msg::CloseSheet))
}

fn date_picker_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Date picker",
        "Compact fields open the platform picker; inline calendars stay visible.",
        body![
            Text::new(format!("Compact: {}", app.date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(app.date)
                .on_change(Msg::Date)
                .accessibility_label("Compact date"),
            caption("Tap the field to open the native date picker."),
            Text::new(format!("Inline: {}", app.inline_date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(app.inline_date)
                .mode(DatePickerMode::Inline)
                .on_change(Msg::InlineDate)
                .accessibility_label("Inline date"),
            caption("The inline calendar reports every selected day."),
            Text::new(format!("Time: {}", app.time))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::time(app.time)
                .time_range(TimeValue::new(8, 0), TimeValue::new(18, 0))
                .on_change(Msg::Time)
                .accessibility_label("Time"),
            caption("Time pickers use the same widget; values are bounded to 08:00-18:00."),
            Text::new(format!(
                "Date and time: {} {}",
                app.date_time_date, app.date_time
            ))
            .size(18)
            .color(COLOR_TEXT),
            DatePicker::date_time(app.date_time_date, app.date_time)
                .on_change(Msg::DateTime)
                .accessibility_label("Date and time"),
            caption("Date-and-time pickers report both components together."),
            Text::new(format!("Bounded: {}", app.range_date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(app.range_date)
                .range(DateValue::new(2026, 1, 1), DateValue::new(2026, 12, 31))
                .on_change(Msg::RangeDate)
                .accessibility_label("Bounded date"),
            caption("Dates outside 2026 are clamped to the nearest bound."),
        ],
    )
}

fn tabs_page(app: &ShowcaseApp) -> Widget<Msg> {
    let content = match app.tab {
        0 => "Overview: the first tab is selected by default.",
        1 => "Details: the app owns the selected index.",
        _ => "Settings: tapping a tab sends the selected index.",
    };
    page(
        "Tabs",
        "A tab bar reports the tapped index; the app owns the selected content.",
        vec![
            Tabs::new(["Overview", "Details", "Settings"])
                .selected(app.tab)
                .on_select(Msg::Tab)
                .child(Text::new(content).size(18).color(COLOR_TEXT).padding(16))
                .into(),
            caption("Tabs composes a TabBar above application-owned content.").into(),
            TabBar::new(["Day", "Week", "Month"])
                .selected(app.tab.min(2))
                .on_select(Msg::Tab)
                .accessibility_label("Period")
                .into(),
        ],
    )
}

fn animations_page(app: &ShowcaseApp) -> Widget<Msg> {
    let open = app.animations;
    let extra: Widget<Msg> = if open {
        Text::new("Entered with a fade and scale.")
            .color(COLOR_ACCENT)
            .animate_enter(220)
            .enter_curve(AnimationCurve::spring(0.7, 0.3))
            .animate_exit(160)
            .exit_curve(AnimationCurve::EaseIn)
            .into()
    } else {
        Spacer::new().height(0).into()
    };
    page(
        "Frames & opacity",
        "Frame size, position and opacity follow state changes with a spring curve.",
        body![
            Button::new(if open { "Hide panel" } else { "Show panel" })
                .on_click(Msg::ToggleAnimations),
            Column::new()
                .animate(320)
                .animation_curve(AnimationCurve::spring(0.72, 0.35))
                .background(if open { COLOR_DONE } else { COLOR_SURFACE })
                .border(
                    if open { 2 } else { 1 },
                    if open { COLOR_ACCENT } else { COLOR_BORDER }
                )
                .corner_radius(if open { 18 } else { 8 })
                .padding(16)
                .spacing(8)
                .width_percent(1.0)
                .child(
                    Text::new(if open {
                        "Panel is open."
                    } else {
                        "Panel is closed."
                    })
                    .bold()
                    .color(COLOR_TEXT),
                )
                .child(extra),
            Text::new("This caption follows a custom cubic Bezier curve.")
                .color(COLOR_MUTED)
                .animate(320)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0)),
            Text::new("Opacity and decoration share the panel's spring.")
                .size(18)
                .color(COLOR_ACCENT)
                .opacity(if open { 1.0 } else { 0.25 })
                .animate(320)
                .animation_curve(AnimationCurve::spring(0.72, 0.35)),
        ],
    )
}

fn animation_decoration_page(app: &ShowcaseApp) -> Widget<Msg> {
    let alt = app.decoration_alt;
    page(
        "Decoration",
        "Fill, gradient, border, corners and elevation interpolate with one transition.",
        body![
            Button::new(if alt { "Cool palette" } else { "Warm palette" })
                .on_click(Msg::ToggleDecoration),
            Column::new()
                .animate(360)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.8, 0.2, 1.0))
                .background(if alt { COLOR_WARM } else { COLOR_COOL })
                .border(
                    if alt { 1 } else { 3 },
                    if alt { COLOR_AMBER } else { COLOR_BLUE },
                )
                .corner_radius(if alt { 10 } else { 30 })
                .elevation(if alt { 2 } else { 12 })
                .padding(20)
                .spacing(8)
                .width_percent(1.0)
                .child(
                    Text::new(if alt { "Warm card" } else { "Cool card" })
                        .bold()
                        .color(COLOR_TEXT),
                )
                .child(caption(
                    "Background, border, corners and elevation animate together."
                )),
            Column::new()
                .animate(360)
                .animation_curve(AnimationCurve::cubic_bezier(0.2, 0.8, 0.2, 1.0))
                .gradient(if alt {
                    Gradient::vertical(0xFFF9_A825, 0xFFE6_5100)
                } else {
                    Gradient::horizontal(0xFF15_65C0, 0xFF6A_1B9A)
                })
                .corner_radius(if alt { 8 } else { 24 })
                .height(90)
                .width_percent(1.0)
                .padding(16)
                .justify_content(Justify::Center)
                .child(
                    Text::new(if alt {
                        "Warm gradient"
                    } else {
                        "Cool gradient"
                    })
                    .bold()
                    .color(0xFFFF_FFFF),
                ),
            caption("The gradient stops animate; changing orientation snaps."),
        ],
    )
}

fn animation_enter_exit_page(app: &ShowcaseApp) -> Widget<Msg> {
    let mut cards = Column::new()
        .animate(320)
        .animation_curve(AnimationCurve::spring(0.75, 0.3))
        .spacing(10)
        .width_percent(1.0);
    for index in 0..app.cards {
        cards = cards.child(
            Row::new()
                .key(format!("card-{index}"))
                .animate(280)
                .animate_enter(220)
                .enter_curve(AnimationCurve::spring(0.7, 0.3))
                .animate_exit(160)
                .exit_curve(AnimationCurve::EaseIn)
                .background(if index % 2 == 0 {
                    COLOR_SURFACE
                } else {
                    COLOR_DONE
                })
                .corner_radius(12)
                .padding(14)
                .width_percent(1.0)
                .child(
                    Text::new(format!("Card {}", index + 1))
                        .bold()
                        .color(COLOR_TEXT),
                )
                .child(Spacer::new())
                .child(Text::new("fades and scales").color(COLOR_MUTED)),
        );
    }
    page(
        "Enter & exit",
        "Created nodes fade and scale in; removed nodes animate out before detaching.",
        body![
            Row::new()
                .spacing(10)
                .child(
                    Button::new("Add card")
                        .on_click(Msg::AddCard)
                        .enabled(app.cards < 4),
                )
                .child(
                    Button::new("Remove card")
                        .on_click(Msg::RemoveCard)
                        .enabled(app.cards > 0),
                ),
            Text::new(format!("{} cards", app.cards))
                .size(18)
                .color(COLOR_TEXT),
            cards,
            Text::new("This caption moves as cards are added or removed.")
                .color(COLOR_MUTED)
                .animate(320),
        ],
    )
}

fn animation_curves_page(app: &ShowcaseApp) -> Widget<Msg> {
    let wide = app.curves_alt;
    let bar = |label: &'static str, color: Color, curve: AnimationCurve| -> Widget<Msg> {
        Column::new()
            .spacing(6)
            .width_percent(1.0)
            .child(Text::new(label).color(COLOR_TEXT))
            .child(
                Spacer::new()
                    .width(if wide { 280 } else { 56 })
                    .height(22)
                    .background(color)
                    .corner_radius(11)
                    .animate(520)
                    .animation_curve(curve),
            )
            .into()
    };
    page(
        "Curves & springs",
        "Four bars run the same width change with different timing curves.",
        body![
            Button::new("Run curves").on_click(Msg::RunCurves),
            Text::new(if wide {
                "Target: wide"
            } else {
                "Target: narrow"
            })
            .size(18)
            .color(COLOR_TEXT),
            bar("Linear", COLOR_BLUE, AnimationCurve::Linear),
            bar(
                "Cubic Bezier",
                COLOR_ACCENT,
                AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0),
            ),
            bar("Spring", COLOR_PURPLE, AnimationCurve::spring(0.55, 0.45)),
            bar("Ease out", COLOR_AMBER, AnimationCurve::EaseOut),
            caption("Run it again to compare how each curve settles."),
        ],
    )
}

fn page_transitions_page() -> Widget<Msg> {
    page(
        "Page transitions",
        "Each screen chooses the native transition used when it is pushed.",
        body![
            Button::new("Push with slide")
                .on_click(Msg::Open("transition-slide"))
                .width_percent(1.0),
            Button::new("Push with fade")
                .on_click(Msg::Open("transition-fade"))
                .width_percent(1.0),
            Button::new("Push with no animation")
                .on_click(Msg::Open("transition-none"))
                .width_percent(1.0),
            caption("Go back after each push to compare another style."),
            caption("Pop reverses the same native transition."),
        ],
    )
}

fn transition_demo_page(key: &'static str) -> Widget<Msg> {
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

fn bottom_sheet_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Bottom sheet",
        "A Rust button asks the session to present a platform-native bottom sheet.",
        body![
            Button::new("Open bottom sheet")
                .on_click(Msg::OpenSheet)
                .width_percent(1.0),
            caption(
                "Android uses a Material BottomSheetDialogFragment; iOS uses UISheetPresentationController. Both size the sheet to its content.",
            ),
            caption("Close it with the sheet's button or drag it down."),
            Button::new("Choose a label")
                .on_click(Msg::OpenChoices)
                .width_percent(1.0),
            caption(&format!("Label: {}", app.label.unwrap_or("none"))),
        ],
    )
}

/// The sections the Scaffold page's drawer switches between.
pub(crate) const DRAWER_SECTIONS: [&str; 3] = ["Inbox", "Archive", "Settings"];

/// Work that does not block the UI: a slow request and a clock.
fn async_page(app: &ShowcaseApp) -> Widget<Msg> {
    let status = match (app.loading, app.loaded) {
        (true, _) => "Loading…".to_string(),
        (false, Some(items)) => format!("Loaded {items} items"),
        (false, None) => "Nothing loaded yet".to_string(),
    };
    let mut status_row = Row::new()
        .spacing(12)
        .align_items(Align::Center)
        .child(Text::new(status).size(16).color(COLOR_TEXT));
    if app.loading {
        status_row = status_row.child(
            ProgressIndicator::indeterminate()
                .color(COLOR_ACCENT)
                .accessibility_label("Loading spinner")
                .width(20)
                .height(20),
        );
    }
    page(
        "Async",
        "update returns a command for slow work; the result arrives as a message.",
        body![
            Button::new("Load")
                .on_click(Msg::Load)
                .enabled(!app.loading),
            status_row,
            // The screen stays live while the request runs.
            Text::new(format!("Taps: {}", app.taps))
                .size(16)
                .color(COLOR_TEXT),
            Button::new("Tap").on_click(Msg::Tap),
            Row::new()
                .width_percent(1.0)
                .align_items(Align::Center)
                .child(Text::new("Clock").size(18).color(COLOR_TEXT))
                .child(Spacer::new())
                .child(
                    Switch::new(app.clock_on)
                        .on_toggle(Msg::Clock)
                        .accessibility_label("Clock"),
                ),
            Text::new(format!("Ticks: {}", app.ticks))
                .size(16)
                .color(COLOR_TEXT),
        ],
    )
}

fn scaffold_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Scaffold",
        "A screen's native chrome: app bar, floating action button, snackbar and drawer.",
        body![
            Text::new(format!("Section: {}", DRAWER_SECTIONS[app.drawer_section]))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(format!("Items: {}", app.scaffold_items))
                .size(18)
                .color(COLOR_TEXT),
            caption("The Add button floats over the content and adds an item."),
            caption("Each addition shows a snackbar; Undo takes the item back."),
            Button::new("Open drawer")
                .on_click(Msg::Drawer(true))
                .width_percent(1.0),
            caption("The drawer also opens with a swipe from the leading edge on Android."),
        ],
    )
}

/// The floating action button, drawer and snackbar of the Scaffold page.
pub(crate) fn scaffold_chrome(app: &ShowcaseApp, scaffold: Scaffold<Msg>) -> Scaffold<Msg> {
    scaffold
        .floating_action_button(
            Fab::new("Add")
                .icon(Icon::new().drawable("ic_add").sf("plus"))
                .on_click(Msg::FabAdd),
        )
        .drawer(
            Drawer::new(DRAWER_SECTIONS.map(DrawerItem::new))
                .selected(app.drawer_section)
                .open(app.drawer_open)
                .on_select(Msg::DrawerGo)
                .on_open(Msg::Drawer(true))
                .on_close(Msg::Drawer(false)),
        )
        .snackbar(app.scaffold_snackbar.then(|| {
            Snackbar::new(format!("Added item {}", app.scaffold_items))
                .action("Undo", Msg::FabUndo)
                .on_dismiss(Msg::SnackbarGone)
        }))
}

fn pager_page(app: &ShowcaseApp) -> Widget<Msg> {
    let selected = app.pager_page.min(2);
    let card = |title: &'static str, body: &'static str, color: Color| -> Widget<Msg> {
        Column::new()
            .background(color)
            .padding(20)
            .spacing(8)
            .child(Text::new(title).size(22).bold().color(0xFFFF_FFFF))
            .child(Text::new(body).size(15).color(0xFFFF_FFFF))
            .into()
    };
    page(
        "View pager",
        "Swipe horizontally or let the app change the selected page.",
        body![
            Text::new(format!("Page {} of 3", selected + 1))
                .size(18)
                .color(COLOR_TEXT),
            Pager::new()
                .selected(selected)
                .on_select(Msg::Page)
                .height(320)
                .accessibility_label("View pager")
                .child(card("One", "The first page.", Color::fixed(0xFF15_65C0)))
                .child(card("Two", "The second page.", Color::fixed(0xFF00_897B)))
                .child(card("Three", "The third page.", Color::fixed(0xFF6A_1B9A))),
            caption("Swiping reports the settled page through on_select."),
        ],
    )
}

fn tabs_view_page(app: &ShowcaseApp) -> Widget<Msg> {
    let selected = app.tabs_view.min(2);
    let page_body = |title: &'static str, detail: &'static str, color: Color| -> Widget<Msg> {
        Column::new()
            .background(color)
            .padding(20)
            .spacing(8)
            .child(Text::new(title).size(22).bold().color(0xFFFF_FFFF))
            .child(Text::new(detail).size(15).color(0xFFFF_FFFF))
            .into()
    };
    page(
        "Tabs view",
        "A tab strip and pager share one action and one selected index.",
        body![
            Text::new(format!(
                "Selected: {}",
                ["Overview", "Details", "Settings"][selected]
            ))
            .size(18)
            .color(COLOR_TEXT),
            TabsView::new(["Overview", "Details", "Settings"])
                .selected(selected)
                .on_select(Msg::TabsView)
                .height(360)
                .child(page_body(
                    "Overview page",
                    "The first tab page.",
                    Color::fixed(0xFF15_65C0),
                ))
                .child(page_body(
                    "Details page",
                    "Details page content.",
                    Color::fixed(0xFF00_897B),
                ))
                .child(page_body(
                    "Settings page",
                    "Settings page content.",
                    Color::fixed(0xFF6A_1B9A),
                )),
            caption("Tapping a tab and swiping the pager both report through on_select."),
        ],
    )
}

fn bottom_navigation_page(app: &ShowcaseApp) -> Widget<Msg> {
    let content = match app.bottom_dest.min(2) {
        0 => "Home destination",
        1 => "Search destination",
        _ => "Settings destination",
    };
    page(
        "Bottom navigation",
        "The native bar is configured on the Scaffold, like the app bar; the page only draws the content above it.",
        body![Text::new(content).size(20).color(COLOR_ACCENT)],
    )
}

/// The native bar declared on the bottom-navigation screen.
pub(crate) fn bottom_navigation(app: &ShowcaseApp) -> BottomNavigation<Msg> {
    BottomNavigation::new([
        BottomNavItem::new("Home", Icon::new().drawable("ic_home").sf("house.fill")),
        BottomNavItem::new(
            "Search",
            Icon::new().drawable("ic_search").sf("magnifyingglass"),
        ),
        BottomNavItem::new(
            "Settings",
            Icon::new().drawable("ic_settings").sf("gearshape.fill"),
        ),
    ])
    .selected(app.bottom_dest.min(2))
    .on_select(Msg::BottomDest)
}

fn toolbar_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Toolbar",
        "The native app bar is configured on the Scaffold, not by page content.",
        body![
            Text::new(format!("Toolbar taps: {}", app.toolbar_taps))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(if app.toolbar_last.is_empty() {
                "No toolbar action yet.".to_string()
            } else {
                format!("Last action: {}", app.toolbar_last)
            })
            .size(18)
            .color(COLOR_ACCENT),
            caption(
                "Tap Refresh or Save in the native bar. The subtitle and actions come from the Screen description.",
            ),
        ],
    )
}

fn slider_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Slider",
        "Continuous sliders report every change; stepped sliders quantize the value.",
        body![
            Text::new(format!("Volume: {:.0}", app.volume))
                .size(18)
                .color(COLOR_TEXT),
            Slider::new(app.volume)
                .min(0.0)
                .max(100.0)
                .on_change(Msg::Volume)
                .accessibility_label("Volume")
                .width_percent(1.0),
            Text::new(format!("Stepped: {:.0}", app.stepped))
                .size(18)
                .color(COLOR_TEXT),
            Slider::new(app.stepped)
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .on_change(Msg::Stepped)
                .accessibility_label("Stepped volume")
                .width_percent(1.0),
            caption("The stepped slider only reports multiples of ten."),
        ],
    )
}

fn progress_page(app: &ShowcaseApp) -> Widget<Msg> {
    page(
        "Progress",
        "A determinate bar driven by application state.",
        body![
            Text::new(format!("{:.0}%", app.progress * 100.0))
                .size(20)
                .color(COLOR_TEXT),
            ProgressIndicator::new(app.progress)
                .color(COLOR_ACCENT)
                .accessibility_label("Progress bar")
                .width_percent(1.0),
            Row::new()
                .spacing(8)
                .child(Button::new("Set 25%").on_click(Msg::Progress(0.25)))
                .child(Button::new("Set 50%").on_click(Msg::Progress(0.5)))
                .child(Button::new("Set 100%").on_click(Msg::Progress(1.0))),
        ],
    )
}

fn spinner_page() -> Widget<Msg> {
    page(
        "Spinner",
        "An indeterminate indicator for work whose end is not known.",
        body![
            ProgressIndicator::indeterminate()
                .color(COLOR_ACCENT)
                .accessibility_label("Loading spinner")
                .width(32)
                .height(32),
            caption("The spinner animates until the node is removed."),
        ],
    )
}

/// Every way an image can fill its frame, each with its name.
const IMAGE_SCALES: [(ImageScale, &str); 5] = [
    (ImageScale::Fit, "Fit"),
    (ImageScale::Fill, "Fill"),
    (ImageScale::Stretch, "Stretch"),
    (ImageScale::Center, "Center"),
    (ImageScale::ScaleDown, "ScaleDown"),
];

/// One picture in every `ImageScale`, each in the same outlined frame, so
/// the frame shows where the image ends.
fn image_scales(name: &str, source: ImageSource) -> Widget<Msg> {
    let mut tiles = Wrap::new().spacing(12).run_spacing(12).width_percent(1.0);
    for (scale, label) in IMAGE_SCALES {
        tiles = tiles.child(
            Column::new()
                .spacing(4)
                .align_items(Align::Start)
                .child(
                    Image::new(source.clone())
                        .scale(scale)
                        .width(140)
                        .height(84)
                        .background(COLOR_SURFACE)
                        .border(1, COLOR_BORDER)
                        .accessibility_label(format!("{name} {label}")),
                )
                .child(caption(label)),
        );
    }
    tiles.into()
}

/// An image outlined so its frame shows, above a caption.
fn sized_image(image: Image<Msg>, label: &str, note: &str) -> Widget<Msg> {
    Column::new()
        .spacing(4)
        .align_items(Align::Start)
        .child(
            image
                .background(COLOR_SURFACE)
                .border(1, COLOR_BORDER)
                .accessibility_label(label),
        )
        .child(caption(note))
        .into()
}

fn image_page() -> Widget<Msg> {
    let heading = |text: &str| Text::new(text).size(18).bold().color(COLOR_TEXT);
    page(
        "Image",
        "Bundled assets load immediately; remote images load from a URL.",
        body![
            Image::new(ImageSource::asset("krabik.webp"))
                .width(96)
                .height(96)
                .corner_radius(18)
                .accessibility_label("Krabik app icon"),
            caption("Bundled asset, 96×96 with rounded corners."),
            Image::new(ImageSource::asset("krabik.webp"))
                .width(72)
                .corner_radius(12)
                .accessibility_label("Intrinsic asset icon"),
            caption("Bundled asset sized from its intrinsic aspect ratio."),
            Image::new(ImageSource::asset("sunrise.svg"))
                .width(240)
                .corner_radius(12)
                .accessibility_label("Vector sunrise"),
            caption(
                "An SVG asset, drawn in Rust at the size it is shown. The sun's glow is an SVG blur filter."
            ),
            Image::new(ImageSource::url("https://picsum.photos/600/300"))
                .width_percent(1.0)
                .aspect_ratio(2.0)
                .corner_radius(16)
                .scale(ImageScale::Fill)
                .accessibility_label("Remote landscape photo"),
            caption("Remote image, 2:1 aspect ratio cropped to fill."),
            heading("How an image fills its frame"),
            caption(
                "The same picture in every ImageScale, in a 140×84 frame. Every mode centres the image."
            ),
            Text::new("A picture larger than the frame").bold(),
            caption("An SVG of 320×180 points: Center crops it, ScaleDown fits it like Fit."),
            image_scales("Large", ImageSource::asset("sunrise.svg")),
            Text::new("A picture smaller than the frame").bold(),
            caption(
                "An SVG of 64×40 points: Fit and Fill enlarge it, Center and ScaleDown keep its size."
            ),
            image_scales("Small", ImageSource::asset("ticket.svg")),
            Text::new("A bitmap").bold(),
            caption(
                "A 192-pixel square WebP, placed by the platform's own image view. Android counts its pixels at the screen's density, iOS as points, so it is smaller on Android."
            ),
            image_scales("Bitmap", ImageSource::asset("krabik.webp")),
            Text::new("A remote image").bold(),
            caption(
                "Loaded from a URL (600×300). A remote image has no size until it loads, so the frame gives it one."
            ),
            image_scales(
                "Remote",
                ImageSource::url("https://picsum.photos/seed/krabik/600/300")
            ),
            heading("Sizing"),
            caption("The 320×180 sunrise and the 64×40 ticket, each outlined at the size it gets."),
            Wrap::new()
                .spacing(12)
                .run_spacing(12)
                .width_percent(1.0)
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg")).width(120),
                    "Sized width",
                    "Width 120: height follows",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg")).height(48),
                    "Sized height",
                    "Height 48: width follows",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(84)
                        .aspect_ratio(1.0),
                    "Sized square",
                    "Square frame: Fit letterboxes",
                ))
                .child(sized_image(
                    Image::new(ImageSource::asset("ticket.svg")),
                    "Sized natural",
                    "No size: its natural 64×40",
                )),
            sized_image(
                Image::new(ImageSource::asset("sunrise.svg")).width_percent(0.5),
                "Sized half",
                "Half the width: height follows",
            ),
            heading("Other options"),
            Row::new()
                .spacing(12)
                .align_items(Align::Center)
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .aspect_ratio(1.0)
                        .scale(ImageScale::Fill)
                        .corner_radius(48)
                        .accessibility_label("Round sunrise"),
                )
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .height(64)
                        .scale(ImageScale::Fill)
                        .corner_radius(8)
                        .border(3, COLOR_ACCENT)
                        .accessibility_label("Bordered sunrise"),
                )
                .child(
                    Image::new(ImageSource::asset("sunrise.svg"))
                        .width(96)
                        .opacity(0.4)
                        .accessibility_label("Faded sunrise"),
                ),
            caption("Fill with corners as large as the image makes a circle; a border; opacity."),
            heading("Icons"),
            Row::new()
                .spacing(16)
                .align_items(Align::Center)
                .child(Image::icon(Icon::search()))
                .child(Image::icon(Icon::search()).size(36))
                .child(Image::icon(Icon::search()).tint(COLOR_ACCENT))
                .child(Image::icon(Icon::check()).tint(COLOR_BLUE).size(36)),
            caption("An icon is 24 points and the text color unless size and tint say otherwise."),
            {
                let mut row = Wrap::new().spacing(16).run_spacing(12).width_percent(1.0);
                for icon in [
                    Icon::add(),
                    Icon::remove(),
                    Icon::close(),
                    Icon::check(),
                    Icon::search(),
                    Icon::chevron_down(),
                    Icon::chevron_up(),
                    Icon::chevron_right(),
                    Icon::more(),
                ] {
                    row = row.child(Image::icon(icon));
                }
                row
            },
            caption("Built-in icons, the same on both platforms."),
            Row::new()
                .spacing(16)
                .align_items(Align::Center)
                .child(
                    Image::icon(Icon::new().drawable("ic_home").sf("house.fill"))
                        .tint(COLOR_BLUE)
                        .accessibility_label("Icon home"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_settings").sf("gearshape.fill"))
                        .accessibility_label("Icon settings"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_save").sf("square.and.arrow.down"))
                        .tint(COLOR_ACCENT)
                        .accessibility_label("Icon save"),
                )
                .child(
                    Image::icon(Icon::new().drawable("ic_refresh").sf("arrow.clockwise"))
                        .size(32)
                        .tint(COLOR_PURPLE)
                        .accessibility_label("Icon refresh"),
                ),
            caption("By name: an Android drawable resource, an SF Symbol on iOS."),
            Image::icon(Icon::new().shared("no-such-icon"))
                .size(36)
                .background(COLOR_SURFACE)
                .border(1, COLOR_BORDER)
                .accessibility_label("Icon missing"),
            caption("A name the platform does not have shows nothing."),
        ],
    )
}

fn scroll_page() -> Widget<Msg> {
    let mut vertical = Column::new().spacing(8).width_percent(1.0);
    for index in 1..=20 {
        vertical = vertical.child(
            Row::new()
                .width_percent(1.0)
                .padding_each(EdgeInsets::symmetric(12, 10))
                .background(if index % 2 == 0 {
                    COLOR_SURFACE
                } else {
                    Color::BACKGROUND
                })
                .corner_radius(8)
                .child(Text::new(format!("Row {index}")).size(15)),
        );
    }

    let mut strip = ScrollView::horizontal()
        .width_percent(1.0)
        .height(52)
        .align_items(Align::Center);
    for (label, color) in [
        ("One", COLOR_BLUE),
        ("Two", COLOR_ACCENT),
        ("Three", COLOR_AMBER),
        ("Four", COLOR_PURPLE),
        ("Five", COLOR_BLUE),
        ("Six", COLOR_ACCENT),
        ("Seven", COLOR_AMBER),
        ("Eight", COLOR_PURPLE),
    ] {
        strip = strip.child(
            Text::new(label)
                .size(14)
                .color(0xFFFF_FFFF)
                .background(color)
                .padding_each(EdgeInsets::symmetric(10, 4))
                .margin_each(EdgeInsets::symmetric(4, 0)),
        );
    }

    page(
        "Scroll view",
        "Vertical and horizontal containers clip their content and scroll natively.",
        body![
            ScrollView::new()
                .width_percent(1.0)
                .height(220)
                .child(vertical),
            caption("Vertical scroll view, 20 rows."),
            strip,
            caption("Horizontal scroll view, eight chips."),
        ],
    )
}

fn list_page(app: &ShowcaseApp) -> Widget<Msg> {
    let items = app.list_items.clone();
    let mut column = Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Windowed list").size(28).bold().color(COLOR_TEXT))
        .child(caption(
            "Only the rows inside the window exist as native widgets.",
        ))
        .child(
            List::new(items)
                .item_height(44)
                .buffer(3)
                .key(|row| row.clone())
                .row(|row| {
                    Row::new()
                        .width_percent(1.0)
                        .padding_each(EdgeInsets::symmetric(12, 8))
                        .background(COLOR_SURFACE)
                        .corner_radius(8)
                        .child(Text::new(row.clone()).size(15))
                        .into()
                }),
        );
    column = column.child(caption("Scroll to keep discovering rows."));
    column.into()
}

/// A scroll view and a recycled list, each with the platform's own
/// pull-to-refresh. The indicator stays for as long as the app says the
/// refresh is going on.
fn refresh_page(app: &ShowcaseApp) -> Widget<Msg> {
    let rows: Vec<String> = (1..=app.refresh_list_count * 5)
        .map(|index| format!("Message {index}"))
        .collect();
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(
            Text::new("Pull to refresh")
                .size(28)
                .bold()
                .color(COLOR_TEXT),
        )
        .child(
            Text::new(format!("Scroll refreshes: {}", app.refresh_scroll_count))
                .size(16)
                .color(COLOR_ACCENT),
        )
        .child(
            ScrollView::new()
                .width_percent(1.0)
                .height(150)
                .background(COLOR_SURFACE)
                .corner_radius(12)
                .on_refresh(Msg::Refresh(RefreshTarget::Scroll))
                .refreshing(app.refreshing == Some(RefreshTarget::Scroll))
                .child(
                    Column::new()
                        .padding(16)
                        .spacing(8)
                        .child(Text::new("Pull this box down").size(16).color(COLOR_TEXT))
                        .child(caption("A scroll view with on_refresh."))
                        .child(caption("The spinner is the platform's own."))
                        .child(Spacer::new().height(120))
                        .child(caption("The end.")),
                ),
        )
        .child(
            Text::new(format!("List refreshes: {}", app.refresh_list_count - 1))
                .size(16)
                .color(COLOR_ACCENT),
        )
        .child(
            List::new(rows)
                .item_height(48)
                .recycled()
                .on_refresh(Msg::Refresh(RefreshTarget::List))
                .refreshing(app.refreshing == Some(RefreshTarget::List))
                .key(|row| row.clone())
                .row(|row| {
                    Row::new()
                        .width_percent(1.0)
                        .height(48)
                        .align_items(Align::Center)
                        .child(Text::new(row.clone()).size(16).color(COLOR_TEXT))
                        .into()
                }),
        )
        .into()
}

fn recycled_list_page(app: &ShowcaseApp) -> Widget<Msg> {
    let items = app.recycled_items.clone();
    let alt = app.recycled_alt;
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(Text::new("Recycled list").size(28).bold().color(COLOR_TEXT))
        .child(caption(
            "A native recycler builds and reuses rows on demand.",
        ))
        .child(
            Row::new()
                .width_percent(1.0)
                .spacing(12)
                .align_items(Align::Center)
                .child(
                    Text::new(format!("Row taps: {}", app.recycled_taps))
                        .size(16)
                        .color(COLOR_ACCENT)
                        .grow(1.0),
                )
                .child(
                    Button::new("Shuffle")
                        .on_click(Msg::RecycledShuffle)
                        .accessibility_label("Shuffle rows"),
                ),
        )
        .child(
            List::new(items)
                .item_height(56)
                .buffer(3)
                .recycled()
                .row_transition(180)
                .key(|row| row.clone())
                .row(move |row| {
                    let label = if alt {
                        format!("{row} · updated")
                    } else {
                        row.clone()
                    };
                    Row::new()
                        .width_percent(1.0)
                        .height(56)
                        .padding_each(EdgeInsets::symmetric(10, 6))
                        .spacing(8)
                        .align_items(Align::Center)
                        .background(COLOR_SURFACE)
                        .corner_radius(8)
                        .child(Text::new(label).size(15).grow(1.0))
                        .child(
                            Button::new("Tap")
                                .on_click(Msg::RecycledTap)
                                .accessibility_label(format!("Tap {row}")),
                        )
                        .into()
                }),
        )
        .into()
}

fn layouts_page() -> Widget<Msg> {
    page(
        "Layouts",
        "Rows, columns and spacers compose with flexbox.",
        body![
            caption("A spacer pushes its siblings to the edges."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .child(chip("Start", COLOR_BLUE))
                .child(Spacer::new())
                .child(chip("End", COLOR_ACCENT)),
            caption("A fixed width next to a growing one."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .child(chip("120dp", COLOR_BLUE).width(120))
                .child(chip("grow", COLOR_ACCENT).grow(1.0)),
            caption("Distribution: space between."),
            Row::new()
                .width_percent(1.0)
                .spacing(8)
                .justify_content(Justify::SpaceBetween)
                .child(chip("A", COLOR_BLUE))
                .child(chip("B", COLOR_AMBER))
                .child(chip("C", COLOR_PURPLE)),
        ],
    )
}

fn environment_page(app: &ShowcaseApp) -> Widget<Msg> {
    let appearance = match app.color_scheme {
        ColorScheme::Light => "light",
        ColorScheme::Dark => "dark",
    };
    page(
        "Environment",
        "The device tells the app its language and appearance, at startup and when they change.",
        body![
            Text::new(format!("Language: {}", app.language))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(format!("Locale: {}", app.locale))
                .size(16)
                .color(COLOR_MUTED),
            Text::new(format!("Appearance: {appearance}"))
                .size(18)
                .color(COLOR_TEXT),
            Spacer::new().height(6),
            Text::new("App appearance")
                .size(18)
                .bold()
                .color(COLOR_TEXT),
            caption(
                "The app can show light or dark whatever the device shows. Native bars follow."
            ),
            RadioGroup::new(["Follow device", "Always light", "Always dark"])
                .selected(match app.appearance {
                    Appearance::System => 0,
                    Appearance::Light => 1,
                    Appearance::Dark => 2,
                })
                .on_select(Msg::Appearance)
                .accessibility_label("App appearance")
                .width_percent(1.0),
            // Strings live in Rust, so the app picks them by language.
            Text::new(match app.language.as_str() {
                "pl" => "Dzień dobry",
                "ja" => "こんにちは",
                _ => "Good morning",
            })
            .size(24)
            .bold()
            .color(COLOR_ACCENT),
        ],
    )
}

fn styling_page() -> Widget<Msg> {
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
                .on_click(Msg::Noop)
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

fn chip(text: &str, color: Color) -> Text<Msg> {
    Text::new(text)
        .size(14)
        .color(0xFFFF_FFFF)
        .background(color)
        .padding_each(EdgeInsets::symmetric(10, 4))
        .corner_radius(6)
}
