//! The app. `krabik run` builds and starts it, `krabik watch` puts every
//! change into the running app.

mod theme;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{Button, Color, Column, Text, Theme, ThemeMode, Widget};

/// Everything the user can do in the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Increment,
    Reset,
}

/// The state of the app.
pub struct Counter {
    count: i64,
}

impl Counter {
    pub fn new() -> Self {
        Self { count: 0 }
    }

    /// Registers the app with the framework. The hosts call this at startup.
    pub fn install() {
        set_app_factory(Self::new);
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Increment => self.count += 1,
            Msg::Reset => self.count = 0,
        }
        Command::none()
    }

    fn view(&self) -> Widget<Msg> {
        // The scaffold is the screen: the platform draws its app bar, and
        // the column is its body. It also has slots for a floating action
        // button, a drawer, a bottom navigation bar and a snackbar.
        Scaffold::new()
            .app_bar(AppBar::new("tester"))
            .body(
                // Every color here comes from the theme `App::theme` returns:
                // the page, the text and the buttons. `Color::PRIMARY` names a
                // role of the theme; the framework takes it from the light or
                // the dark palette, whichever is on screen.
                Column::new()
                    .padding(24)
                    .spacing(12)
                    .child(
                        Text::new(format!("Count: {}", self.count))
                            .size(24)
                            .bold()
                            .color(Color::PRIMARY),
                    )
                    .child(Button::filled("+1").on_click(Msg::Increment))
                    .child(Button::outlined("Reset").on_click(Msg::Reset)),
            )
            .into()
    }
}

impl App for Counter {
    /// The app's light and dark palettes, from `theme.rs`, and which one to
    /// show: `ThemeMode::System` follows the device, `ThemeMode::Light` and
    /// `ThemeMode::Dark` always show one. Keep the mode in the state to let
    /// the user choose it.
    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK).mode(ThemeMode::System)
    }
}

// Lets `krabik watch` hand a rebuilt library to the running app. The state
// is kept as long as the layout of `Counter` and `Msg` stays the same.
krabik_ui_dsl::hot_reload!(Counter);

/// Called by the iOS host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "C" fn tester_install() {
    Counter::install();
}

/// Called by the Android host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_example_tester_AppBridge_install<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {
    Counter::install();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_resets() {
        let mut app = Counter::new();
        let _ = app.update(Msg::Increment);
        let _ = app.update(Msg::Increment);
        assert_eq!(app.count, 2);

        let _ = app.update(Msg::Reset);
        assert_eq!(app.count, 0);
    }
}
