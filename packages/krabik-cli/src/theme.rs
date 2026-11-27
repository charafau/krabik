//! The color theme of a created app: one palette, written out as the Android
//! theme (light and night), the iOS accent color, and Rust constants.
//!
//! Colors reach the screen three ways. Android's native widgets read the
//! Material 3 theme attributes, iOS's native controls take the app's accent
//! color, and content drawn by Rust uses `Color::adaptive(light, dark)`. All
//! three are generated from [`PALETTE`], so they always agree, and a new
//! palette means changing that one table.

/// One color role of the palette, with its value in each appearance.
pub(crate) struct Role {
    /// The Material 3 name of the role in camel case, e.g. `onPrimary`.
    pub(crate) name: &'static str,
    /// The theme attribute Android's Material Components read it from.
    pub(crate) android_attr: &'static str,
    /// The RGB value in the light appearance.
    pub(crate) light: u32,
    /// The RGB value in the dark appearance.
    pub(crate) dark: u32,
}

/// Shorthand for one row of [`PALETTE`].
const fn role(name: &'static str, android_attr: &'static str, light: u32, dark: u32) -> Role {
    Role {
        name,
        android_attr,
        light,
        dark,
    }
}

/// The sample palette of a created app.
///
/// The first 19 roles of each appearance come from a palette made with a
/// Material 3 theme generator. The others fill the roles it does not show,
/// with values that go with its surfaces: the background is the surface,
/// and the outline, inverse and surface container roles are Material 3's
/// neutral tones. Material Components draw the switch track, dialogs, menus
/// and sheets from the surface containers, so they are needed even though
/// a palette tool rarely lists them.
pub(crate) const PALETTE: [Role; 34] = [
    role("primary", "colorPrimary", 0x6366F1, 0x4F52DD),
    role("onPrimary", "colorOnPrimary", 0xFFFFFF, 0xFFFFFF),
    role(
        "primaryContainer",
        "colorPrimaryContainer",
        0xB3B6FF,
        0x272AB5,
    ),
    role(
        "onPrimaryContainer",
        "colorOnPrimaryContainer",
        0x3B3EC9,
        0xFFFFFF,
    ),
    role("secondary", "colorSecondary", 0xEC4899, 0xD83485),
    role("onSecondary", "colorOnSecondary", 0x000000, 0x000000),
    role(
        "secondaryContainer",
        "colorSecondaryContainer",
        0xFF98E9,
        0xB00C5D,
    ),
    role(
        "onSecondaryContainer",
        "colorOnSecondaryContainer",
        0xC42071,
        0xFFFFFF,
    ),
    role("tertiary", "colorTertiary", 0x10B981, 0x00A56D),
    role("onTertiary", "colorOnTertiary", 0x000000, 0x000000),
    role(
        "tertiaryContainer",
        "colorTertiaryContainer",
        0x60FFD1,
        0x007D45,
    ),
    role(
        "onTertiaryContainer",
        "colorOnTertiaryContainer",
        0x009159,
        0xFFFFFF,
    ),
    role("error", "colorError", 0xBA1A1A, 0xFFB4AB),
    role("onError", "colorOnError", 0xFFFFFF, 0x000000),
    role("errorContainer", "colorErrorContainer", 0xFFDAD6, 0x93000A),
    role(
        "onErrorContainer",
        "colorOnErrorContainer",
        0x93000A,
        0xFFFFFF,
    ),
    role("surface", "colorSurface", 0xFFFBFE, 0x10090D),
    role("onSurface", "colorOnSurface", 0x1C1B1F, 0xE6E0E9),
    role(
        "onSurfaceVariant",
        "colorOnSurfaceVariant",
        0x49454F,
        0xCAC4D0,
    ),
    // Filled in to match the surfaces above.
    role("background", "android:colorBackground", 0xFFFBFE, 0x10090D),
    role("onBackground", "colorOnBackground", 0x1C1B1F, 0xE6E0E9),
    role("surfaceVariant", "colorSurfaceVariant", 0xE7E0EC, 0x49454F),
    role("outline", "colorOutline", 0x79747E, 0x938F99),
    role("outlineVariant", "colorOutlineVariant", 0xCAC4D0, 0x49454F),
    role("inverseSurface", "colorSurfaceInverse", 0x313033, 0xE6E0E9),
    role(
        "inverseOnSurface",
        "colorOnSurfaceInverse",
        0xF4EFF4,
        0x322F35,
    ),
    role("inversePrimary", "colorPrimaryInverse", 0xB3B6FF, 0x6366F1),
    role("surfaceDim", "colorSurfaceDim", 0xDED8E1, 0x141218),
    role("surfaceBright", "colorSurfaceBright", 0xFEF7FF, 0x3B383E),
    role(
        "surfaceContainerLowest",
        "colorSurfaceContainerLowest",
        0xFFFFFF,
        0x0F0D13,
    ),
    role(
        "surfaceContainerLow",
        "colorSurfaceContainerLow",
        0xF7F2FA,
        0x1D1B20,
    ),
    role(
        "surfaceContainer",
        "colorSurfaceContainer",
        0xF3EDF7,
        0x211F26,
    ),
    role(
        "surfaceContainerHigh",
        "colorSurfaceContainerHigh",
        0xECE6F0,
        0x2B2930,
    ),
    role(
        "surfaceContainerHighest",
        "colorSurfaceContainerHighest",
        0xE6E0E9,
        0x36343B,
    ),
];

/// The role whose color tints iOS's native controls.
const ACCENT: &str = "primary";

/// A camel-case role name in snake case: `onPrimary` → `on_primary`.
fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            snake.push('_');
        }
        snake.push(c.to_ascii_lowercase());
    }
    snake
}

/// `res/values/colors.xml`: every role in both appearances, named the way
/// the Material Theme Builder names its export.
pub(crate) fn colors_xml() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <!-- The app's palette, for the light theme (values/themes.xml) and the\n     \
         dark one (values-night/themes.xml). Rust code has the same colors in\n     \
         rust/src/theme.rs, and iOS its accent color in\n     \
         ios/Sources/Assets.xcassets: change them together. -->\n<resources>\n",
    );
    for (scheme, value) in [
        ("light", (|role: &Role| role.light) as fn(&Role) -> u32),
        ("dark", |role: &Role| role.dark),
    ] {
        for role in &PALETTE {
            xml.push_str(&format!(
                "    <color name=\"md_theme_{scheme}_{}\">#{:06X}</color>\n",
                snake_case(role.name),
                value(role)
            ));
        }
    }
    xml.push_str("</resources>\n");
    xml
}

/// `res/values/themes.xml` (light) or `res/values-night/themes.xml` (dark):
/// the app's theme, with every Material 3 color attribute set.
pub(crate) fn themes_xml(dark: bool) -> String {
    let (parent, scheme, folder) = if dark {
        ("Theme.Material3.Dark.NoActionBar", "dark", "values-night")
    } else {
        ("Theme.Material3.Light.NoActionBar", "light", "values")
    };
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <!-- The app's {scheme} theme ({folder}/). Android picks values-night/ when\n     \
         the device is in dark mode. The colors are in values/colors.xml. -->\n\
         <resources>\n    <style name=\"Theme.KrabikUiDsl\" parent=\"{parent}\">\n"
    );
    for role in &PALETTE {
        xml.push_str(&format!(
            "        <item name=\"{}\">@color/md_theme_{scheme}_{}</item>\n",
            role.android_attr,
            snake_case(role.name)
        ));
    }
    xml.push_str("    </style>\n</resources>\n");
    xml
}

/// One role of the sample type scale: the Material 3 sizes, line heights
/// and letter spacing, with heavier display, headline and label weights.
struct TypeRole {
    /// The field of `Typography`.
    field: &'static str,
    /// The font size in points.
    size: &'static str,
    /// The line height in points.
    line_height: &'static str,
    /// The letter spacing in points; `None` for none.
    letter_spacing: Option<&'static str>,
    /// The `FontWeight` variant.
    weight: &'static str,
}

/// A role of [`TYPE_SCALE`].
const fn type_role(
    field: &'static str,
    size: &'static str,
    line_height: &'static str,
    letter_spacing: Option<&'static str>,
    weight: &'static str,
) -> TypeRole {
    TypeRole {
        field,
        size,
        line_height,
        letter_spacing,
        weight,
    }
}

/// The sample type scale of a created app, one entry per `TextRole`.
const TYPE_SCALE: [TypeRole; 15] = [
    type_role("display_large", "57.0", "64.0", Some("-0.25"), "Bold"),
    type_role("display_medium", "45.0", "52.0", None, "Bold"),
    type_role("display_small", "36.0", "44.0", None, "Bold"),
    type_role("headline_large", "32.0", "40.0", None, "SemiBold"),
    type_role("headline_medium", "28.0", "36.0", None, "SemiBold"),
    type_role("headline_small", "24.0", "32.0", None, "SemiBold"),
    type_role("title_large", "22.0", "28.0", None, "Medium"),
    type_role("title_medium", "16.0", "24.0", Some("0.15"), "Medium"),
    type_role("title_small", "14.0", "20.0", Some("0.1"), "Medium"),
    type_role("body_large", "16.0", "24.0", Some("0.5"), "Normal"),
    type_role("body_medium", "14.0", "20.0", Some("0.25"), "Normal"),
    type_role("body_small", "12.0", "16.0", Some("0.4"), "Normal"),
    type_role("label_large", "14.0", "20.0", Some("0.1"), "SemiBold"),
    type_role("label_medium", "12.0", "16.0", Some("0.5"), "SemiBold"),
    type_role("label_small", "11.0", "16.0", Some("0.5"), "SemiBold"),
];

/// One `Typography` field as rustfmt lays it out: the whole chain on one
/// line when it is short enough, one call per line otherwise.
fn type_field(role: &TypeRole) -> String {
    let mut calls = vec![format!(
        "TextStyle::new({}, FontWeight::{})",
        role.size, role.weight
    )];
    calls.push(format!(".line_height({})", role.line_height));
    if let Some(spacing) = role.letter_spacing {
        calls.push(format!(".letter_spacing({spacing})"));
    }
    let chain = calls.concat();
    // rustfmt's `chain_width` is 60 by default.
    if chain.len() <= 60 {
        format!("    {}: {chain},\n", role.field)
    } else {
        let mut field = format!("    {}: {}", role.field, calls[0]);
        for call in &calls[1..] {
            field.push_str(&format!("\n        {call}"));
        }
        field.push_str(",\n");
        field
    }
}

/// `rust/src/theme.rs` of the app: the light and dark palettes and the
/// type scale.
pub(crate) fn theme_rs() -> String {
    let mut rust = String::from(
        "//! The app's colors: a palette for the light appearance and one for the\n\
         //! dark, with a color for every Material 3 color role. `App::theme` in\n\
         //! `lib.rs` puts them in a `Theme` and picks the mode, and the framework\n\
         //! paints its default colors from the palette on screen: text, buttons,\n\
         //! sliders, dividers, the page and the native chrome around it. Use a\n\
         //! role anywhere with the named color, e.g. `Color::PRIMARY` or\n\
         //! `Color::ON_PRIMARY` for text on it.\n\
         //!\n\
         //! The Android theme has the same colors in\n\
         //! `android/app/src/main/res/values/colors.xml`, for what shows before\n\
         //! Rust does and for dialogs, and iOS its accent color (primary) in\n\
         //! `ios/Sources/Assets.xcassets`: change them together.\n\
         //!\n\
         //! `TYPOGRAPHY` is the app's type scale: a style per text role, used\n\
         //! with `Text::new(..).style(TextRole::HeadlineLarge)`.\n\
         \n\
         use krabik_ui_dsl::ui::{FontWeight, Palette, TextStyle, Typography};\n",
    );
    for (name, doc, dark) in [
        ("LIGHT", "The app's colors in the light appearance.", false),
        ("DARK", "The app's colors in the dark appearance.", true),
    ] {
        rust.push_str(&format!(
            "\n/// {doc}\npub const {name}: Palette = Palette {{\n"
        ));
        for role in &PALETTE {
            let value = if dark { role.dark } else { role.light };
            rust.push_str(&format!(
                "    {}: {},\n",
                snake_case(role.name),
                argb_literal(value)
            ));
        }
        rust.push_str("};\n");
    }
    rust.push_str(
        "\n/// The app's text styles, one per text role, in the system font. Name a\n\
         /// bundled font file in `heading_font` (display, headline, title) or\n\
         /// `body_font` (body, label) to use another.\n\
         pub const TYPOGRAPHY: Typography = Typography {\n",
    );
    for role in &TYPE_SCALE {
        rust.push_str(&type_field(role));
    }
    rust.push_str("    heading_font: None,\n    body_font: None,\n};\n");
    rust
}

/// An opaque color as a Rust literal: `0xFF63_66F1`.
fn argb_literal(rgb: u32) -> String {
    let argb = 0xFF00_0000 | rgb;
    format!("0x{:04X}_{:04X}", argb >> 16, argb & 0xFFFF)
}

/// `Assets.xcassets/Contents.json`: the catalog itself.
pub(crate) const ASSETS_CONTENTS_JSON: &str =
    "{\n  \"info\" : {\n    \"author\" : \"xcode\",\n    \"version\" : 1\n  }\n}\n";

/// `Assets.xcassets/AccentColor.colorset/Contents.json`: the accent color
/// iOS tints the app's native controls with, in both appearances.
pub(crate) fn accent_colorset_json() -> String {
    let accent = PALETTE
        .iter()
        .find(|role| role.name == ACCENT)
        .expect("the palette has the accent role");
    format!(
        "{{\n  \"colors\" : [\n{},\n{}\n  ],\n  \"info\" : {{\n    \"author\" : \"xcode\",\n    \"version\" : 1\n  }}\n}}\n",
        color_entry(accent.light, false),
        color_entry(accent.dark, true)
    )
}

/// One appearance of an asset-catalog color.
fn color_entry(rgb: u32, dark: bool) -> String {
    let appearance = if dark {
        "      \"appearances\" : [\n        {\n          \"appearance\" : \"luminosity\",\n          \"value\" : \"dark\"\n        }\n      ],\n"
    } else {
        ""
    };
    format!(
        "    {{\n{appearance}      \"color\" : {{\n        \"color-space\" : \"srgb\",\n        \"components\" : {{\n          \"alpha\" : \"1.000\",\n          \"blue\" : \"0x{:02X}\",\n          \"green\" : \"0x{:02X}\",\n          \"red\" : \"0x{:02X}\"\n        }}\n      }},\n      \"idiom\" : \"universal\"\n    }}",
        rgb & 0xFF,
        (rgb >> 8) & 0xFF,
        (rgb >> 16) & 0xFF
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_splits_on_capitals() {
        assert_eq!(snake_case("primary"), "primary");
        assert_eq!(snake_case("onPrimaryContainer"), "on_primary_container");
    }

    #[test]
    fn argb_literal_is_opaque_and_grouped() {
        assert_eq!(argb_literal(0x6366F1), "0xFF63_66F1");
        assert_eq!(argb_literal(0x000000), "0xFF00_0000");
    }

    #[test]
    fn every_text_role_is_in_the_typography() {
        let rust = theme_rs();
        for role in &TYPE_SCALE {
            assert!(
                rust.contains(&format!("    {}: TextStyle::new(", role.field)),
                "{}",
                role.field
            );
        }
        assert!(rust.contains(
            "    display_large: TextStyle::new(57.0, FontWeight::Bold)\n        .line_height(64.0)"
        ));
    }

    #[test]
    fn every_role_reaches_every_output() {
        let colors = colors_xml();
        let light = themes_xml(false);
        let dark = themes_xml(true);
        let rust = theme_rs();
        for role in &PALETTE {
            let snake = snake_case(role.name);
            assert!(
                colors.contains(&format!("md_theme_light_{snake}\">#{:06X}<", role.light)),
                "{}",
                role.name
            );
            assert!(
                colors.contains(&format!("md_theme_dark_{snake}\">#{:06X}<", role.dark)),
                "{}",
                role.name
            );
            assert!(light.contains(&format!(
                "<item name=\"{}\">@color/md_theme_light_{snake}</item>",
                role.android_attr
            )));
            assert!(dark.contains(&format!(
                "<item name=\"{}\">@color/md_theme_dark_{snake}</item>",
                role.android_attr
            )));
            let light_value = format!("    {snake}: {},", argb_literal(role.light));
            let dark_value = format!("    {snake}: {},", argb_literal(role.dark));
            let (light_rust, dark_rust) = rust.split_once("pub const DARK").expect("two palettes");
            assert!(light_rust.contains(&light_value), "{}", role.name);
            assert!(dark_rust.contains(&dark_value), "{}", role.name);
        }
    }

    #[test]
    fn each_theme_has_its_own_parent() {
        assert!(themes_xml(false).contains("parent=\"Theme.Material3.Light.NoActionBar\""));
        assert!(themes_xml(true).contains("parent=\"Theme.Material3.Dark.NoActionBar\""));
    }

    #[test]
    fn roles_and_attributes_are_unique() {
        for (i, a) in PALETTE.iter().enumerate() {
            for b in &PALETTE[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!(a.android_attr, b.android_attr);
            }
        }
    }

    #[test]
    fn the_accent_color_has_a_dark_variant() {
        let json = accent_colorset_json();
        // primary: 6366F1 light, 4F52DD dark
        assert!(json.contains("\"red\" : \"0x63\""), "{json}");
        assert!(json.contains("\"red\" : \"0x4F\""), "{json}");
        assert!(json.contains("\"value\" : \"dark\""), "{json}");
    }
}
