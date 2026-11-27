//! The app's colors: a palette for the light appearance and one for the
//! dark, with a color for every Material 3 color role. `App::theme` in
//! `lib.rs` puts them in a `Theme` and picks the mode, and the framework
//! paints its default colors from the palette on screen: text, buttons,
//! sliders, dividers, the page and the native chrome around it. Use a
//! role anywhere with the named color, e.g. `Color::PRIMARY` or
//! `Color::ON_PRIMARY` for text on it.
//!
//! The Android theme has the same colors in
//! `android/app/src/main/res/values/colors.xml`, for what shows before
//! Rust does and for dialogs, and iOS its accent color (primary) in
//! `ios/Sources/Assets.xcassets`: change them together.
//!
//! `TYPOGRAPHY` is the app's type scale: a style per text role, used
//! with `Text::new(..).style(TextRole::HeadlineLarge)`.

use krabik_ui_dsl::ui::{FontWeight, Palette, TextStyle, Typography};

/// The app's colors in the light appearance.
pub const LIGHT: Palette = Palette {
    primary: 0xFF63_66F1,
    on_primary: 0xFFFF_FFFF,
    primary_container: 0xFFB3_B6FF,
    on_primary_container: 0xFF3B_3EC9,
    secondary: 0xFFEC_4899,
    on_secondary: 0xFF00_0000,
    secondary_container: 0xFFFF_98E9,
    on_secondary_container: 0xFFC4_2071,
    tertiary: 0xFF10_B981,
    on_tertiary: 0xFF00_0000,
    tertiary_container: 0xFF60_FFD1,
    on_tertiary_container: 0xFF00_9159,
    error: 0xFFBA_1A1A,
    on_error: 0xFFFF_FFFF,
    error_container: 0xFFFF_DAD6,
    on_error_container: 0xFF93_000A,
    surface: 0xFFFF_FBFE,
    on_surface: 0xFF1C_1B1F,
    on_surface_variant: 0xFF49_454F,
    background: 0xFFFF_FBFE,
    on_background: 0xFF1C_1B1F,
    surface_variant: 0xFFE7_E0EC,
    outline: 0xFF79_747E,
    outline_variant: 0xFFCA_C4D0,
    inverse_surface: 0xFF31_3033,
    inverse_on_surface: 0xFFF4_EFF4,
    inverse_primary: 0xFFB3_B6FF,
    surface_dim: 0xFFDE_D8E1,
    surface_bright: 0xFFFE_F7FF,
    surface_container_lowest: 0xFFFF_FFFF,
    surface_container_low: 0xFFF7_F2FA,
    surface_container: 0xFFF3_EDF7,
    surface_container_high: 0xFFEC_E6F0,
    surface_container_highest: 0xFFE6_E0E9,
};

/// The app's colors in the dark appearance.
pub const DARK: Palette = Palette {
    primary: 0xFF4F_52DD,
    on_primary: 0xFFFF_FFFF,
    primary_container: 0xFF27_2AB5,
    on_primary_container: 0xFFFF_FFFF,
    secondary: 0xFFD8_3485,
    on_secondary: 0xFF00_0000,
    secondary_container: 0xFFB0_0C5D,
    on_secondary_container: 0xFFFF_FFFF,
    tertiary: 0xFF00_A56D,
    on_tertiary: 0xFF00_0000,
    tertiary_container: 0xFF00_7D45,
    on_tertiary_container: 0xFFFF_FFFF,
    error: 0xFFFF_B4AB,
    on_error: 0xFF00_0000,
    error_container: 0xFF93_000A,
    on_error_container: 0xFFFF_FFFF,
    surface: 0xFF10_090D,
    on_surface: 0xFFE6_E0E9,
    on_surface_variant: 0xFFCA_C4D0,
    background: 0xFF10_090D,
    on_background: 0xFFE6_E0E9,
    surface_variant: 0xFF49_454F,
    outline: 0xFF93_8F99,
    outline_variant: 0xFF49_454F,
    inverse_surface: 0xFFE6_E0E9,
    inverse_on_surface: 0xFF32_2F35,
    inverse_primary: 0xFF63_66F1,
    surface_dim: 0xFF14_1218,
    surface_bright: 0xFF3B_383E,
    surface_container_lowest: 0xFF0F_0D13,
    surface_container_low: 0xFF1D_1B20,
    surface_container: 0xFF21_1F26,
    surface_container_high: 0xFF2B_2930,
    surface_container_highest: 0xFF36_343B,
};

/// The app's text styles, one per text role, in the system font. Name a
/// bundled font file in `heading_font` (display, headline, title) or
/// `body_font` (body, label) to use another.
pub const TYPOGRAPHY: Typography = Typography {
    display_large: TextStyle::new(57.0, FontWeight::Bold)
        .line_height(64.0)
        .letter_spacing(-0.25),
    display_medium: TextStyle::new(45.0, FontWeight::Bold).line_height(52.0),
    display_small: TextStyle::new(36.0, FontWeight::Bold).line_height(44.0),
    headline_large: TextStyle::new(32.0, FontWeight::SemiBold).line_height(40.0),
    headline_medium: TextStyle::new(28.0, FontWeight::SemiBold).line_height(36.0),
    headline_small: TextStyle::new(24.0, FontWeight::SemiBold).line_height(32.0),
    title_large: TextStyle::new(22.0, FontWeight::Medium).line_height(28.0),
    title_medium: TextStyle::new(16.0, FontWeight::Medium)
        .line_height(24.0)
        .letter_spacing(0.15),
    title_small: TextStyle::new(14.0, FontWeight::Medium)
        .line_height(20.0)
        .letter_spacing(0.1),
    body_large: TextStyle::new(16.0, FontWeight::Normal)
        .line_height(24.0)
        .letter_spacing(0.5),
    body_medium: TextStyle::new(14.0, FontWeight::Normal)
        .line_height(20.0)
        .letter_spacing(0.25),
    body_small: TextStyle::new(12.0, FontWeight::Normal)
        .line_height(16.0)
        .letter_spacing(0.4),
    label_large: TextStyle::new(14.0, FontWeight::SemiBold)
        .line_height(20.0)
        .letter_spacing(0.1),
    label_medium: TextStyle::new(12.0, FontWeight::SemiBold)
        .line_height(16.0)
        .letter_spacing(0.5),
    label_small: TextStyle::new(11.0, FontWeight::SemiBold)
        .line_height(16.0)
        .letter_spacing(0.5),
    heading_font: None,
    body_font: None,
};
