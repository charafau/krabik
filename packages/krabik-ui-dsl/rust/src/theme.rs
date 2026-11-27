//! The colours of the whole application, by the part they play.
//!
//! A [`Palette`] names one colour for every role of the Material 3 colour
//! system: the primary accent, the text on it, the page, the cards on the
//! page, the lines between them, and so on. A [`Theme`] is a light palette,
//! a dark palette and the [`ThemeMode`] that picks between them, like
//! Flutter's `theme`, `darkTheme` and `themeMode`.
//!
//! The application returns its theme from
//! [`App::theme`](crate::app::App::theme), and every default colour of the
//! framework follows it: text, buttons, sliders, dividers, chips, the page
//! behind the content and the native chrome around it.
//!
//! The named colours on [`Color`], such as [`Color::PRIMARY`] or
//! [`Color::TEXT`], stand for a role rather than a value. The engine looks
//! them up in the palette of the appearance on screen when it builds the
//! tree, so an application uses them wherever it wants the theme's colour:
//!
//! ```
//! use krabik_ui_dsl::ui::{Color, Palette, Text, Theme, ThemeMode};
//!
//! const LIGHT: Palette = Palette { primary: 0xFF63_66F1, ..Palette::LIGHT };
//! const DARK: Palette = Palette { primary: 0xFF4F_52DD, ..Palette::DARK };
//! const BRAND: Theme = Theme::new(LIGHT, DARK).mode(ThemeMode::System);
//!
//! // Painted in `LIGHT.primary` or `DARK.primary` when the application
//! // returns `BRAND`.
//! let title: Text<()> = Text::new("Inbox").color(Color::PRIMARY);
//! # let _ = (title, BRAND);
//! ```
//!
//! A colour made with [`Color::fixed`] or [`Color::adaptive`] is the same
//! whatever the theme.

use crate::style::{Color, ColorScheme};
use crate::typography::Typography;

/// Declares the roles once: the [`ThemeRole`] variants, the [`Theme`] fields,
/// the named colours on [`Color`] and the default values all come from this
/// one list, so they cannot drift apart.
macro_rules! roles {
    ($(
        $(#[doc = $doc:literal])*
        $field:ident, $variant:ident, $constant:ident, $light:literal, $dark:literal;
    )*) => {
        /// One role of the colour system: the part a colour plays.
        ///
        /// [`Palette::get`] gives a palette's colour for a role.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum ThemeRole {
            $(
                $(#[doc = $doc])*
                $variant,
            )*
        }

        /// The colours of one appearance, light or dark: an ARGB value per
        /// [`ThemeRole`].
        ///
        /// The names follow Material 3, so a scheme from the Material Theme
        /// Builder maps field by field. Start from [`Palette::LIGHT`] or
        /// [`Palette::DARK`] and change what differs:
        ///
        /// ```
        /// use krabik_ui_dsl::ui::Palette;
        ///
        /// const LIGHT: Palette = Palette {
        ///     primary: 0xFF63_66F1,
        ///     on_primary: 0xFFFF_FFFF,
        ///     ..Palette::LIGHT
        /// };
        /// # let _ = LIGHT;
        /// ```
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Palette {
            $(
                $(#[doc = $doc])*
                pub $field: u32,
            )*
        }

        impl Palette {
            /// The framework's own light colours: a blue accent on white.
            pub const LIGHT: Self = Self {
                $($field: $light,)*
            };

            /// The framework's own dark colours: a light blue accent on near
            /// black.
            pub const DARK: Self = Self {
                $($field: $dark,)*
            };

            /// The palette's ARGB value for `role`.
            pub const fn get(&self, role: ThemeRole) -> u32 {
                match role {
                    $(ThemeRole::$variant => self.$field,)*
                }
            }
        }

        /// The colours that stand for a role of the application's theme.
        ///
        /// Each one holds the values of [`Theme::DEFAULT`], which is what it
        /// shows until the engine looks it up in the application's theme.
        impl Color {
            $(
                $(#[doc = $doc])*
                ///
                /// Follows the application's [`Theme`].
                pub const $constant: Self = Self::of_role(ThemeRole::$variant, $light, $dark);
            )*
        }

        #[cfg(test)]
        const ALL_ROLES: &[ThemeRole] = &[$(ThemeRole::$variant,)*];
    };
}

roles! {
    /// The main accent: filled buttons, sliders, progress, the switch.
    primary, Primary, PRIMARY, 0xFF21_96F3, 0xFF64_B5F6;
    /// Text and icons on [`Palette::primary`].
    on_primary, OnPrimary, ON_PRIMARY, 0xFFFF_FFFF, 0xFFFF_FFFF;
    /// A quieter fill in the accent's hue, such as a floating action button.
    primary_container, PrimaryContainer, PRIMARY_CONTAINER, 0xFFD1_E4FF, 0xFF00_4A77;
    /// Text and icons on [`Palette::primary_container`].
    on_primary_container, OnPrimaryContainer, ON_PRIMARY_CONTAINER, 0xFF00_1D36, 0xFFD1_E4FF;
    /// A second accent, for less prominent parts.
    secondary, Secondary, SECONDARY, 0xFF53_5F70, 0xFFBB_C7DB;
    /// Text and icons on [`Palette::secondary`].
    on_secondary, OnSecondary, ON_SECONDARY, 0xFFFF_FFFF, 0xFF25_3140;
    /// A fill for selected items: a selected chip, the bottom navigation's
    /// indicator.
    secondary_container, SecondaryContainer, SECONDARY_CONTAINER, 0x3321_96F3, 0x4064_B5F6;
    /// Text and icons on [`Palette::secondary_container`].
    on_secondary_container, OnSecondaryContainer, ON_SECONDARY_CONTAINER, 0xFF10_1C2B, 0xFFD7_E3F7;
    /// A third accent, to set something apart.
    tertiary, Tertiary, TERTIARY, 0xFF6B_5778, 0xFFD7_BEE4;
    /// Text and icons on [`Palette::tertiary`].
    on_tertiary, OnTertiary, ON_TERTIARY, 0xFFFF_FFFF, 0xFF3B_2948;
    /// A quieter fill in the third accent's hue.
    tertiary_container, TertiaryContainer, TERTIARY_CONTAINER, 0xFFF2_DAFF, 0xFF52_3F5F;
    /// Text and icons on [`Palette::tertiary_container`].
    on_tertiary_container, OnTertiaryContainer, ON_TERTIARY_CONTAINER, 0xFF25_1431, 0xFFF2_DAFF;
    /// Errors: a wrong field, a failed action.
    error, Error, ERROR, 0xFFBA_1A1A, 0xFFFF_B4AB;
    /// Text and icons on [`Palette::error`].
    on_error, OnError, ON_ERROR, 0xFFFF_FFFF, 0xFF69_0005;
    /// A quieter fill for errors, such as a banner.
    error_container, ErrorContainer, ERROR_CONTAINER, 0xFFFF_DAD6, 0xFF93_000A;
    /// Text and icons on [`Palette::error_container`].
    on_error_container, OnErrorContainer, ON_ERROR_CONTAINER, 0xFF41_0002, 0xFFFF_DAD6;
    /// The page behind the content.
    background, Background, BACKGROUND, 0xFFFF_FFFF, 0xFF12_1212;
    /// Text and icons on [`Palette::background`].
    on_background, OnBackground, ON_BACKGROUND, 0xFF00_0000, 0xFFE6_E1E5;
    /// The page and the bars around it: the toolbar, the status bar. Its
    /// named colour is [`Color::PAGE_SURFACE`], because [`Color::SURFACE`]
    /// already means a card.
    surface, Surface, PAGE_SURFACE, 0xFFFF_FFFF, 0xFF12_1212;
    /// Text and icons on the surfaces: the default colour of text.
    on_surface, OnSurface, ON_SURFACE, 0xFF00_0000, 0xFFE6_E1E5;
    /// A surface that stands apart from the page.
    surface_variant, SurfaceVariant, SURFACE_VARIANT, 0xFFDF_E2EB, 0xFF43_474E;
    /// Text that should stand back: captions, hints, secondary labels.
    on_surface_variant, OnSurfaceVariant, ON_SURFACE_VARIANT, 0xFF66_6666, 0xFFA8_A8A8;
    /// Lines that must be seen: the border of an outlined field, the
    /// switch's track.
    outline, Outline, OUTLINE_STRONG, 0xFF73_777F, 0xFF8D_9199;
    /// Lines that only separate: dividers, the border of a card or chip.
    outline_variant, OutlineVariant, OUTLINE_VARIANT, 0xFFD0_D0D0, 0xFF3A_3A3A;
    /// A surface in the opposite appearance, such as a snackbar.
    inverse_surface, InverseSurface, INVERSE_SURFACE, 0xFF2F_3033, 0xFFE2_E2E6;
    /// Text and icons on [`Palette::inverse_surface`].
    inverse_on_surface, InverseOnSurface, INVERSE_ON_SURFACE, 0xFFF1_F0F4, 0xFF2F_3033;
    /// The accent on [`Palette::inverse_surface`].
    inverse_primary, InversePrimary, INVERSE_PRIMARY, 0xFF64_B5F6, 0xFF21_96F3;
    /// The dimmest surface.
    surface_dim, SurfaceDim, SURFACE_DIM, 0xFFDA_DADA, 0xFF12_1212;
    /// The brightest surface.
    surface_bright, SurfaceBright, SURFACE_BRIGHT, 0xFFFF_FFFF, 0xFF38_3838;
    /// The container that stands out least from the page.
    surface_container_lowest, SurfaceContainerLowest, SURFACE_CONTAINER_LOWEST, 0xFFFF_FFFF, 0xFF0D_0D0D;
    /// A container that stands out a little from the page.
    surface_container_low, SurfaceContainerLow, SURFACE_CONTAINER_LOW, 0xFFF9_F9F9, 0xFF1A_1A1A;
    /// A card or field on the page; the bottom navigation.
    surface_container, SurfaceContainer, SURFACE_CONTAINER, 0xFFF4_F4F4, 0xFF1E_1E1E;
    /// A container that stands out more: a menu, a dialog.
    surface_container_high, SurfaceContainerHigh, SURFACE_CONTAINER_HIGH, 0xFFEE_EEEE, 0xFF28_2828;
    /// The container that stands out most: the switch's track when off.
    surface_container_highest, SurfaceContainerHighest, SURFACE_CONTAINER_HIGHEST, 0xFFE8_E8E8, 0xFF33_3333;
}

/// Which of the theme's palettes the application shows, like Flutter's
/// `ThemeMode`.
///
/// It decides the colours Rust paints and the native chrome around them:
/// app bars, tab bars, alerts, sheets and the system bars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// The light or the dark palette, whichever the device shows.
    #[default]
    System,
    /// The light palette, whatever the device shows.
    Light,
    /// The dark palette, whatever the device shows.
    Dark,
}

impl ThemeMode {
    /// The number the native controllers know the mode by: 0 follows the
    /// device, 1 is light, 2 is dark.
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn code(self) -> i32 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }
}

/// The colours of the whole application: a palette for the light
/// appearance, one for the dark, and the mode that picks between them.
///
/// [`App::theme`](crate::app::App::theme) returns it. It is Flutter's
/// `theme`, `darkTheme` and `themeMode`:
///
/// ```
/// use krabik_ui_dsl::ui::{Palette, Theme, ThemeMode};
///
/// const LIGHT: Palette = Palette { primary: 0xFF63_66F1, ..Palette::LIGHT };
/// const DARK: Palette = Palette { primary: 0xFF4F_52DD, ..Palette::DARK };
///
/// // Follows the device.
/// let theme = Theme::new(LIGHT, DARK);
/// // Always dark, for a user who chose it in the app's settings.
/// let dark = Theme::new(LIGHT, DARK).mode(ThemeMode::Dark);
/// # let _ = (theme, dark);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// The colours of the light appearance.
    pub light: Palette,
    /// The colours of the dark appearance.
    pub dark: Palette,
    /// Which palette is shown: the device's choice, or always one.
    pub mode: ThemeMode,
    /// The text styles, one per [`TextRole`](crate::typography::TextRole),
    /// the same in both appearances.
    pub typography: Typography,
}

impl Theme {
    /// The framework's own colours, following the device. An application
    /// that returns no theme looks like this.
    pub const DEFAULT: Self = Self::new(Palette::LIGHT, Palette::DARK);

    /// A theme with `light` and `dark`, following the device.
    pub const fn new(light: Palette, dark: Palette) -> Self {
        Self {
            light,
            dark,
            mode: ThemeMode::System,
            typography: Typography::DEFAULT,
        }
    }

    /// The same theme, with its texts in `typography`.
    pub const fn typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// The same theme, shown in `mode`.
    pub const fn mode(mut self, mode: ThemeMode) -> Self {
        self.mode = mode;
        self
    }

    /// The palette for `scheme`.
    pub const fn palette(&self, scheme: ColorScheme) -> &Palette {
        match scheme {
            ColorScheme::Light => &self.light,
            ColorScheme::Dark => &self.dark,
        }
    }

    /// The theme's colour for `role`, with its light and its dark value.
    pub const fn get(&self, role: ThemeRole) -> Color {
        Color::adaptive(self.light.get(role), self.dark.get(role))
    }

    /// Whether the two themes have the same colours, whatever their modes.
    pub(crate) fn same_colors(&self, other: &Self) -> bool {
        self.light == other.light && self.dark == other.dark
    }
}

/// The roles the native chrome is coloured with, in the order
/// [`chrome_colors`] sends them. The Kotlin `KrabikTheme` and the Swift
/// `KrabikTheme` read them by these positions; change all three together.
pub(crate) const CHROME_ROLES: [ThemeRole; 12] = [
    ThemeRole::Primary,
    ThemeRole::OnPrimary,
    ThemeRole::PrimaryContainer,
    ThemeRole::OnPrimaryContainer,
    ThemeRole::SecondaryContainer,
    ThemeRole::Surface,
    ThemeRole::OnSurface,
    ThemeRole::OnSurfaceVariant,
    ThemeRole::Background,
    ThemeRole::Outline,
    ThemeRole::SurfaceContainer,
    ThemeRole::SurfaceContainerHighest,
];

/// The theme's chrome colours for the native side: for each of
/// [`CHROME_ROLES`], the light ARGB value and then the dark one. The
/// platform picks the value for the appearance it shows.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn chrome_colors(theme: &Theme) -> Vec<i32> {
    CHROME_ROLES
        .iter()
        .flat_map(|&role| {
            // The platforms take ARGB as a signed 32-bit number.
            [theme.light.get(role) as i32, theme.dark.get(role) as i32]
        })
        .collect()
}

impl Default for Theme {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default theme with an indigo primary colour.
    fn brand() -> Theme {
        Theme::new(
            Palette {
                primary: 0xFF63_66F1,
                ..Palette::LIGHT
            },
            Palette {
                primary: 0xFF4F_52DD,
                ..Palette::DARK
            },
        )
    }

    #[test]
    fn every_named_colour_stands_for_its_role() {
        let theme = Theme::DEFAULT;
        for &role in ALL_ROLES {
            assert_eq!(
                theme.get(role).role(),
                None,
                "{role:?}: theme values are plain"
            );
        }
        assert_eq!(Color::PRIMARY.role(), Some(ThemeRole::Primary));
        assert_eq!(Color::PAGE_SURFACE.role(), Some(ThemeRole::Surface));
        assert_eq!(ALL_ROLES.len(), 34);
    }

    #[test]
    fn the_default_theme_keeps_the_framework_colours() {
        let pairs = [
            (Color::TEXT, ThemeRole::OnSurface),
            (Color::SECONDARY_TEXT, ThemeRole::OnSurfaceVariant),
            (Color::BACKGROUND, ThemeRole::Background),
            (Color::SURFACE, ThemeRole::SurfaceContainer),
            (Color::OUTLINE, ThemeRole::OutlineVariant),
            (Color::ACCENT, ThemeRole::Primary),
        ];
        for (named, role) in pairs {
            for scheme in [ColorScheme::Light, ColorScheme::Dark] {
                let value = Theme::DEFAULT.palette(scheme).get(role);
                assert_eq!(named.resolve(scheme).argb(), value, "{role:?}");
            }
        }
        assert_eq!(Palette::LIGHT.on_surface, 0xFF00_0000);
        assert_eq!(Palette::DARK.primary, 0xFF64_B5F6);
        assert_eq!(Theme::DEFAULT.mode, ThemeMode::System);
    }

    #[test]
    fn the_chrome_gets_a_light_and_a_dark_value_per_role() {
        let colors = chrome_colors(&brand());
        assert_eq!(colors.len(), CHROME_ROLES.len() * 2);
        // Primary comes first, light then dark.
        assert_eq!(colors[0] as u32, 0xFF63_66F1);
        assert_eq!(colors[1] as u32, 0xFF4F_52DD);
    }

    #[test]
    fn the_mode_does_not_change_the_colours() {
        let dark = brand().mode(ThemeMode::Dark);
        assert_eq!(dark.mode, ThemeMode::Dark);
        assert!(dark.same_colors(&brand()));
        assert!(!dark.same_colors(&Theme::DEFAULT));
    }

    #[test]
    fn a_role_takes_the_palette_of_the_appearance_and_a_fixed_colour_does_not() {
        let theme = brand();
        let light = crate::style::ColorContext::new(ColorScheme::Light, &theme);
        let dark = crate::style::ColorContext::new(ColorScheme::Dark, &theme);

        assert_eq!(Color::PRIMARY.resolve_in(&light).argb(), 0xFF63_66F1);
        assert_eq!(Color::PRIMARY.resolve_in(&dark).argb(), 0xFF4F_52DD);
        assert_eq!(Color::ACCENT.resolve_in(&dark).argb(), 0xFF4F_52DD);
        // A resolved colour no longer refers to the theme.
        assert_eq!(Color::PRIMARY.resolve_in(&light).role(), None);

        let fixed = Color::fixed(0xFF12_3456);
        assert_eq!(fixed.resolve_in(&dark).argb(), 0xFF12_3456);
        let adaptive = Color::adaptive(0xFF11_1111, 0xFFEE_EEEE);
        assert_eq!(adaptive.resolve_in(&dark).argb(), 0xFFEE_EEEE);
    }
}
