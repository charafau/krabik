//! Text: sizes, weights, styles, spacing, colors, alignment, truncation,
//! rich text and fonts from files. It has no state.

use krabik_ui_dsl::ui::{Font, FontWeight, Span, Text, TextAlign, Widget};

use crate::common::{
    COLOR_ACCENT, COLOR_BLUE, COLOR_MUTED, COLOR_SURFACE, COLOR_TEXT, FONT_SCRIPT, body, page,
};

/// The page; it has no state and sends no messages.
pub fn view<M: 'static>() -> Widget<M> {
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
