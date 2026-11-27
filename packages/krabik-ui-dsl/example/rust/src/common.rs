//! What every example page shares: the frame around a page, a caption and
//! the showcase's colours. An example file only imports from here, never from
//! another example.

use krabik_ui_dsl::ui::{Align, Color, Column, ScrollView, Text, Widget};

pub(crate) const COLOR_TEXT: Color = Color::adaptive(0xFF20_2125, 0xFFE8_EAED);
pub(crate) const COLOR_MUTED: Color = Color::adaptive(0xFF66_6666, 0xFFA0_A4A8);
pub(crate) const COLOR_SURFACE: Color = Color::adaptive(0xFFF4_F4F4, 0xFF2A_2B2E);
pub(crate) const COLOR_DONE: Color = Color::adaptive(0xFFE6_F4EA, 0xFF1E_3A2A);
pub(crate) const COLOR_ACCENT: Color = Color::adaptive(0xFF00_897B, 0xFF4D_B6AC);
pub(crate) const COLOR_BLUE: Color = Color::fixed(0xFF15_65C0);
pub(crate) const COLOR_AMBER: Color = Color::fixed(0xFFF9_A825);
pub(crate) const COLOR_PURPLE: Color = Color::fixed(0xFF6A_1B9A);
/// The two tints alternate rows use.
pub(crate) const COLOR_WARM: Color = Color::adaptive(0xFFFF_F3E0, 0xFF4A_3520);
pub(crate) const COLOR_COOL: Color = Color::adaptive(0xFFE3_F2FD, 0xFF17_324D);
pub(crate) const COLOR_BORDER: Color = Color::adaptive(0xFFDD_DDDD, 0xFF44_474A);
/// A font file bundled with both platform apps (Pacifico, SIL Open Font
/// License; see `Pacifico-OFL.txt`).
pub(crate) const FONT_SCRIPT: &str = "Pacifico-Regular.ttf";

/// A muted secondary line of copy.
pub(crate) fn caption<M>(text: &str) -> Text<M> {
    Text::new(text).size(14).color(COLOR_MUTED)
}

/// A bold section heading inside a page.
pub(crate) fn heading<M>(text: &str) -> Text<M> {
    Text::new(text).size(18).bold().color(COLOR_TEXT)
}

/// Turns a list of widgets of different types into a page body.
macro_rules! body {
    ($($item:expr),* $(,)?) => {
        vec![$($item.into()),*]
    };
}
pub(crate) use body;

/// The standard page: a title, a subtitle and the body, in a scroll view.
pub(crate) fn page<M: 'static>(title: &str, subtitle: &str, body: Vec<Widget<M>>) -> Widget<M> {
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
