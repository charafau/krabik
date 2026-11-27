//! Environment: the device tells the app its language and appearance, at
//! startup and when they change, and the app can pick its own appearance.

use krabik_ui_dsl::app::Environment;
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{ColorScheme, RadioGroup, Spacer, Text, ThemeMode, Widget};

use crate::common::{COLOR_ACCENT, COLOR_MUTED, COLOR_TEXT, body, caption, page};

// State

/// What the device last reported, and the appearance chosen on the page.
/// `App::theme` reads `appearance`, so the choice applies to the whole app.
#[derive(Debug)]
pub struct EnvironmentState {
    language: String,
    locale: String,
    color_scheme: ColorScheme,
    appearance: ThemeMode,
}

impl Default for EnvironmentState {
    fn default() -> Self {
        Self {
            language: String::new(),
            locale: String::new(),
            color_scheme: ColorScheme::Light,
            appearance: ThemeMode::System,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EnvironmentMsg {
    /// The device's language or appearance, at startup and when it changes.
    Changed(Environment),
    /// The page's choice: follow the device, light or dark.
    Appearance(usize),
}

impl EnvironmentState {
    pub fn update(&mut self, msg: EnvironmentMsg) -> Command<EnvironmentMsg> {
        match msg {
            EnvironmentMsg::Changed(environment) => {
                self.language = environment.language();
                self.locale = environment.locale;
                self.color_scheme = environment.color_scheme;
            }
            EnvironmentMsg::Appearance(index) => {
                self.appearance = match index {
                    1 => ThemeMode::Light,
                    2 => ThemeMode::Dark,
                    _ => ThemeMode::System,
                };
            }
        }
        Command::none()
    }

    /// The appearance the app shows.
    pub fn appearance(&self) -> ThemeMode {
        self.appearance
    }
}

// View

pub fn view(state: &EnvironmentState) -> Widget<EnvironmentMsg> {
    let appearance = match state.color_scheme {
        ColorScheme::Light => "light",
        ColorScheme::Dark => "dark",
    };
    page(
        "Environment",
        "The device tells the app its language and appearance, at startup and when they change.",
        body![
            Text::new(format!("Language: {}", state.language))
                .size(18)
                .color(COLOR_TEXT),
            Text::new(format!("Locale: {}", state.locale))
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
                .selected(match state.appearance {
                    ThemeMode::System => 0,
                    ThemeMode::Light => 1,
                    ThemeMode::Dark => 2,
                })
                .on_select(EnvironmentMsg::Appearance)
                .accessibility_label("App appearance")
                .width_percent(1.0),
            // Strings live in Rust, so the app picks them by language.
            Text::new(match state.language.as_str() {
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
