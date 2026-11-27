//! The text styles of the whole application, by the part a text plays.
//!
//! A [`Typography`] names one [`TextStyle`] for every role of the Material 3
//! type scale: display, headline, title, body and label, each large, medium
//! and small. It is part of the application's
//! [`Theme`](crate::theme::Theme), like Flutter's `TextTheme`, and a text
//! refers to a role instead of spelling out a size:
//!
//! ```
//! use krabik_ui_dsl::ui::{Text, TextRole};
//!
//! let title: Text<()> = Text::new("Inbox").style(TextRole::HeadlineLarge);
//! # let _ = title;
//! ```
//!
//! The engine looks the role up in the theme when it builds the tree, so
//! changing the typography restyles every text that uses it. A size, weight,
//! line height, letter spacing or font set on the text after `style` stays:
//! the last call wins.

use crate::style::{Font, FontWeight};

/// How a text of one role looks: its size, weight, line height and letter
/// spacing, all in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// The font size.
    pub size: f32,
    /// The font weight.
    pub weight: FontWeight,
    /// The height of one line; the font's own when `None`.
    pub line_height: Option<f32>,
    /// Extra space between two characters; negative values tighten the
    /// text.
    pub letter_spacing: f32,
}

impl TextStyle {
    /// A style of `size` points in `weight`, with the font's own line height
    /// and no extra letter spacing.
    pub const fn new(size: f32, weight: FontWeight) -> Self {
        Self {
            size,
            weight,
            line_height: None,
            letter_spacing: 0.0,
        }
    }

    /// The same style with lines `height` points apart.
    pub const fn line_height(mut self, height: f32) -> Self {
        self.line_height = Some(height);
        self
    }

    /// The same style with `spacing` points between characters.
    pub const fn letter_spacing(mut self, spacing: f32) -> Self {
        self.letter_spacing = spacing;
        self
    }
}

/// Declares the roles once: the [`TextRole`] variants, the [`Typography`]
/// fields and both built-in typographies come from this one list.
///
/// Each role has its Material 3 baseline style and the framework's default,
/// which keeps the look texts had before typography was part of the theme.
macro_rules! roles {
    ($(
        $(#[doc = $doc:literal])*
        $field:ident, $variant:ident, $heading:literal,
        material: $material:expr,
        default: $default:expr;
    )*) => {
        /// One role of the type scale: the part a text plays.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum TextRole {
            $(
                $(#[doc = $doc])*
                $variant,
            )*
        }

        impl TextRole {
            /// Whether the role is a heading (display, headline, title),
            /// which takes [`Typography::heading_font`] rather than
            /// [`Typography::body_font`].
            pub const fn is_heading(self) -> bool {
                match self {
                    $(Self::$variant => $heading,)*
                }
            }
        }

        /// The text styles of an application, one per [`TextRole`], and the
        /// fonts they are drawn in.
        ///
        /// Start from [`Typography::MATERIAL`] or [`Typography::DEFAULT`] and
        /// change what differs:
        ///
        /// ```
        /// use krabik_ui_dsl::ui::{FontWeight, TextStyle, Typography};
        ///
        /// const TYPE: Typography = Typography {
        ///     display_large: TextStyle::new(57.0, FontWeight::Bold)
        ///         .line_height(64.0)
        ///         .letter_spacing(-0.25),
        ///     ..Typography::MATERIAL
        /// };
        /// # let _ = TYPE;
        /// ```
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Typography {
            $(
                $(#[doc = $doc])*
                pub $field: TextStyle,
            )*
            /// A font file bundled with the application for display,
            /// headline and title texts, such as `fonts/Inter-Bold.ttf`; the
            /// system font when `None`.
            pub heading_font: Option<&'static str>,
            /// A font file bundled with the application for body and label
            /// texts; the system font when `None`.
            pub body_font: Option<&'static str>,
        }

        impl Typography {
            /// The Material 3 baseline type scale, in the system font.
            pub const MATERIAL: Self = Self {
                $($field: $material,)*
                heading_font: None,
                body_font: None,
            };

            /// The framework's own text styles: the Material 3 sizes and
            /// weights without line heights or letter spacing, with body
            /// text at 16 points and button labels at 16 points, medium. An
            /// application that sets no typography looks like this.
            pub const DEFAULT: Self = Self {
                $($field: $default,)*
                heading_font: None,
                body_font: None,
            };

            /// The style for `role`.
            pub const fn get(&self, role: TextRole) -> TextStyle {
                match role {
                    $(TextRole::$variant => self.$field,)*
                }
            }

            /// The bundled font for `role`, if the typography names one.
            pub const fn font(&self, role: TextRole) -> Option<&'static str> {
                if role.is_heading() {
                    self.heading_font
                } else {
                    self.body_font
                }
            }
        }

        #[cfg(test)]
        const ALL_ROLES: &[TextRole] = &[$(TextRole::$variant,)*];
    };
}

/// A Material 3 style: size, line height, letter spacing and weight.
const fn m3(size: f32, line_height: f32, spacing: f32, weight: FontWeight) -> TextStyle {
    TextStyle::new(size, weight)
        .line_height(line_height)
        .letter_spacing(spacing)
}

const REGULAR: FontWeight = FontWeight::Normal;
const MEDIUM: FontWeight = FontWeight::Medium;

roles! {
    /// The largest text on a screen, such as a big number.
    display_large, DisplayLarge, true,
        material: m3(57.0, 64.0, -0.25, REGULAR),
        default: TextStyle::new(57.0, REGULAR);
    /// A large display text.
    display_medium, DisplayMedium, true,
        material: m3(45.0, 52.0, 0.0, REGULAR),
        default: TextStyle::new(45.0, REGULAR);
    /// The smallest display text.
    display_small, DisplaySmall, true,
        material: m3(36.0, 44.0, 0.0, REGULAR),
        default: TextStyle::new(36.0, REGULAR);
    /// The heading of a screen.
    headline_large, HeadlineLarge, true,
        material: m3(32.0, 40.0, 0.0, REGULAR),
        default: TextStyle::new(32.0, REGULAR);
    /// The heading of a section.
    headline_medium, HeadlineMedium, true,
        material: m3(28.0, 36.0, 0.0, REGULAR),
        default: TextStyle::new(28.0, REGULAR);
    /// A smaller heading.
    headline_small, HeadlineSmall, true,
        material: m3(24.0, 32.0, 0.0, REGULAR),
        default: TextStyle::new(24.0, REGULAR);
    /// The title of a dialog or a large card.
    title_large, TitleLarge, true,
        material: m3(22.0, 28.0, 0.0, REGULAR),
        default: TextStyle::new(22.0, REGULAR);
    /// The title of a list item or card.
    title_medium, TitleMedium, true,
        material: m3(16.0, 24.0, 0.15, MEDIUM),
        default: TextStyle::new(16.0, MEDIUM);
    /// A small title.
    title_small, TitleSmall, true,
        material: m3(14.0, 20.0, 0.1, MEDIUM),
        default: TextStyle::new(14.0, MEDIUM);
    /// Longer text meant for reading. The default style of a [`Text`](crate::ui::Text).
    body_large, BodyLarge, false,
        material: m3(16.0, 24.0, 0.5, REGULAR),
        default: TextStyle::new(16.0, REGULAR);
    /// The usual text of an app: a list item's subtitle, a description.
    body_medium, BodyMedium, false,
        material: m3(14.0, 20.0, 0.25, REGULAR),
        default: TextStyle::new(14.0, REGULAR);
    /// Secondary information and captions.
    body_small, BodySmall, false,
        material: m3(12.0, 16.0, 0.4, REGULAR),
        default: TextStyle::new(12.0, REGULAR);
    /// The label of a filled or outlined button, a tab or a chip.
    label_large, LabelLarge, false,
        material: m3(14.0, 20.0, 0.1, MEDIUM),
        default: TextStyle::new(16.0, MEDIUM);
    /// A smaller label.
    label_medium, LabelMedium, false,
        material: m3(12.0, 16.0, 0.5, MEDIUM),
        default: TextStyle::new(12.0, MEDIUM);
    /// The smallest label, such as a badge.
    label_small, LabelSmall, false,
        material: m3(11.0, 16.0, 0.5, MEDIUM),
        default: TextStyle::new(11.0, MEDIUM);
}

impl Default for Typography {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The role a text widget takes its style from, and which of its
/// properties were set by hand and so stay as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Typeset {
    /// The role, or `None` for a text that keeps the sizes it was given.
    pub role: Option<TextRole>,
    /// One bit per property set by hand; see the constants below.
    set_by_hand: u8,
}

impl Typeset {
    /// The size was set by hand.
    pub(crate) const SIZE: u8 = 1;
    /// The weight was set by hand.
    pub(crate) const WEIGHT: u8 = 1 << 1;
    /// The line height was set by hand.
    pub(crate) const LINE_HEIGHT: u8 = 1 << 2;
    /// The letter spacing was set by hand.
    pub(crate) const LETTER_SPACING: u8 = 1 << 3;
    /// The font was set by hand.
    pub(crate) const FONT: u8 = 1 << 4;

    /// A text that takes its style from `role`.
    pub const fn role(role: TextRole) -> Self {
        Self {
            role: Some(role),
            set_by_hand: 0,
        }
    }

    /// Takes the style from `role` from now on, forgetting what was set by
    /// hand before: the last call wins.
    pub(crate) fn restyle(&mut self, role: TextRole) {
        *self = Self::role(role);
    }

    /// Marks `property` as set by hand.
    pub(crate) fn mark(&mut self, property: u8) {
        self.set_by_hand |= property;
    }

    /// The style and font to fill in, and which properties to leave alone,
    /// or `None` for a text without a role.
    pub(crate) fn lookup(
        &self,
        typography: &Typography,
    ) -> Option<(TextStyle, Option<&'static str>, Keep)> {
        let role = self.role?;
        Some((
            typography.get(role),
            typography.font(role),
            Keep(self.set_by_hand),
        ))
    }
}

/// The properties of a text that were set by hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Keep(u8);

impl Keep {
    /// Whether `property` keeps the value set by hand.
    pub(crate) fn has(self, property: u8) -> bool {
        self.0 & property != 0
    }
}

/// Fills in a text's size and weight, and its font when the typography
/// names one, from its role.
pub(crate) fn fill(
    typeset: &Typeset,
    typography: &Typography,
    size: &mut f32,
    weight: &mut FontWeight,
) -> Option<(TextStyle, Option<&'static str>, Keep)> {
    let found = typeset.lookup(typography)?;
    let (style, _, keep) = found;
    if !keep.has(Typeset::SIZE) {
        *size = style.size;
    }
    if !keep.has(Typeset::WEIGHT) {
        *weight = style.weight;
    }
    Some(found)
}

/// The font a role's typography names, as a [`Font`].
pub(crate) fn role_font(path: Option<&'static str>) -> Option<Font> {
    path.map(Font::asset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_has_a_style_in_both_typographies() {
        assert_eq!(ALL_ROLES.len(), 15);
        for &role in ALL_ROLES {
            let material = Typography::MATERIAL.get(role);
            let default = Typography::DEFAULT.get(role);
            assert!(
                material.size > 0.0 && material.line_height.is_some(),
                "{role:?}"
            );
            assert_eq!(default.line_height, None, "{role:?}");
            assert_eq!(default.letter_spacing, 0.0, "{role:?}");
        }
    }

    #[test]
    fn the_default_keeps_the_framework_sizes() {
        // A plain text and a filled button looked like this before.
        assert_eq!(
            Typography::DEFAULT.body_large,
            TextStyle::new(16.0, FontWeight::Normal)
        );
        assert_eq!(
            Typography::DEFAULT.label_large,
            TextStyle::new(16.0, FontWeight::Medium)
        );
        // A list item's subtitle.
        assert_eq!(Typography::DEFAULT.body_medium.size, 14.0);
    }

    #[test]
    fn material_follows_the_baseline() {
        let m = Typography::MATERIAL;
        assert_eq!(m.display_large, m3(57.0, 64.0, -0.25, FontWeight::Normal));
        assert_eq!(m.label_small, m3(11.0, 16.0, 0.5, FontWeight::Medium));
    }

    #[test]
    fn headings_and_body_take_their_own_font() {
        let typography = Typography {
            heading_font: Some("fonts/Heading.ttf"),
            body_font: Some("fonts/Body.ttf"),
            ..Typography::DEFAULT
        };
        assert_eq!(
            typography.font(TextRole::TitleSmall),
            Some("fonts/Heading.ttf")
        );
        assert_eq!(
            typography.font(TextRole::LabelLarge),
            Some("fonts/Body.ttf")
        );
    }

    #[test]
    fn the_last_call_wins() {
        let typography = Typography::MATERIAL;
        let (mut size, mut weight) = (30.0, FontWeight::Bold);

        // Set by hand after the role: kept.
        let mut typeset = Typeset::role(TextRole::BodySmall);
        typeset.mark(Typeset::SIZE);
        fill(&typeset, &typography, &mut size, &mut weight);
        assert_eq!((size, weight), (30.0, FontWeight::Normal));

        // The role after the size: the role's.
        typeset.restyle(TextRole::BodySmall);
        fill(&typeset, &typography, &mut size, &mut weight);
        assert_eq!(size, 12.0);

        // No role: left alone.
        let (mut size, mut weight) = (30.0, FontWeight::Bold);
        fill(&Typeset::default(), &typography, &mut size, &mut weight);
        assert_eq!((size, weight), (30.0, FontWeight::Bold));
    }
}
