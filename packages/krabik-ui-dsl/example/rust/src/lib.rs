//! A widget showcase built with the UI DSL.
//!
//! The home screen lists every widget; each entry opens a native navigation
//! screen that demonstrates that widget in isolation. The application publishes
//! its route stack through [`App::navigation`] and builds each screen through
//! [`App::screen`]; the platform supplies the native navigation controller.
//!
//! Where things are:
//!
//! - `examples/<name>.rs`: one example each, with its own state, messages,
//!   `update` and view. Start there to see how a widget is used.
//! - `catalog.rs`: the home screen, and the table of every screen's key and
//!   title.
//! - `common.rs`: the page frame, a caption and the colours examples share.
//! - this file: the navigation stack, and the `App` hooks that ask the
//!   examples for screens, dialogs, sheets, timers and the theme.
//!
//! The app is a normal Rust crate that depends on [`krabik_ui_dsl`], implements
//! [`App`], and registers itself through [`set_app_factory`]. The iOS shell in
//! `../ios` links it and the Android shell in `../android` loads its cdylib.

mod catalog;
mod common;
mod examples;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{App, Component, Environment, set_app_factory};
use krabik_ui_dsl::command::{Command, Subscription};
use krabik_ui_dsl::navigation::{Navigation, Route};
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::ui::{Theme, Widget};

use examples::transitions::{self, TransitionsMsg};
use examples::{ExampleMsg, Examples};

/// Everything that can happen in the showcase.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// Opens the screen with this key; `home` returns to the catalog.
    Open(&'static str),
    /// The system or toolbar back action.
    Back,
    /// The device's language or appearance, at startup and when it changes.
    Environment(Environment),
    /// Something happened in one of the examples.
    Example(ExampleMsg),
}

/// The state of the showcase application.
pub struct ShowcaseApp {
    /// The native navigation stack, starting at `home`.
    stack: Vec<&'static str>,
    /// Every example, with its own state.
    examples: Examples,
}

impl ShowcaseApp {
    /// Creates the showcase on its home page.
    pub fn new() -> Self {
        Self {
            stack: vec!["home"],
            examples: Examples::new(),
        }
    }

    /// Registers the showcase as the global application factory.
    ///
    /// The host shell calls this once at startup, before creating the root
    /// view; the framework has no application until one is registered.
    pub fn install() {
        set_app_factory(Self::new);
    }

    /// Pushes a screen. Only real screens are pushed, and never twice in a
    /// row.
    fn open(&mut self, key: &'static str) {
        if key == "home" {
            self.stack.truncate(1);
        } else if self.stack.last() != Some(&key) && self.examples.view(key).is_some() {
            self.stack.push(key);
        }
    }
}

impl Default for ShowcaseApp {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for ShowcaseApp {
    type Msg = Msg;

    /// Not shown: with navigation, the first screen is the root.
    fn view(&self) -> Widget<Msg> {
        catalog::home()
    }

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Open(key) => self.open(key),
            // Back closes whatever is on top: an alert, the sheet, a screen.
            Msg::Back => match self.examples.close_overlay() {
                Some(close) => return self.update(Msg::Example(close)),
                None => {
                    if self.stack.len() > 1 {
                        self.stack.pop();
                    }
                }
            },
            Msg::Environment(environment) => {
                return self.update(Msg::Example(Examples::environment_changed(&environment)));
            }
            // An example cannot push a screen itself, so the app handles the
            // Page transitions buttons before the message would reach it.
            Msg::Example(ExampleMsg::Transitions(TransitionsMsg::Open(key))) => self.open(key),
            Msg::Example(msg) => return self.examples.update(msg).map(Msg::Example),
        }
        Command::none()
    }
}

impl App for ShowcaseApp {
    /// The framework's colours, in the mode chosen on the Environment page.
    fn theme(&self) -> Theme {
        Theme::DEFAULT.mode(self.examples.theme_mode())
    }

    fn environment_changed(&self, environment: &Environment) -> Option<Msg> {
        Some(Msg::Environment(environment.clone()))
    }

    fn subscriptions(&self) -> Vec<Subscription<Msg>> {
        self.examples
            .subscriptions()
            .into_iter()
            .map(|subscription| subscription.map(Msg::Example))
            .collect()
    }

    fn navigation(&self) -> Option<Navigation<Self::Msg>> {
        let routes = self
            .stack
            .iter()
            .map(|key| Route::new(*key).transition(transitions::transition(key)));
        // Back leaves the top screen; on the catalog the platform leaves
        // the app.
        Some(Navigation::new(routes).on_back(Msg::Back))
    }

    fn screen(&self, key: &str) -> Option<Widget<Msg>> {
        if key == "home" {
            let scaffold = krabik_ui_dsl::scaffold::Scaffold::new()
                .app_bar(krabik_ui_dsl::scaffold::AppBar::new(catalog::title(key)))
                .body(catalog::home());
            return Some(scaffold.into());
        }
        Some(self.examples.screen(key)?.map(Msg::Example))
    }

    fn dialog(&self) -> Option<Dialog<Msg>> {
        self.examples.dialog(Msg::Example)
    }

    fn sheet(&self) -> Option<BottomSheet<Msg>> {
        self.examples.sheet(Msg::Example)
    }

    /// Back first closes whatever is open on top of the screen, also on the
    /// catalog. Leaving a screen is `Navigation::on_back`.
    fn back(&self) -> Option<Msg> {
        self.examples.overlay_open().then_some(Msg::Back)
    }
}

/// C entry point called by the iOS host before creating the root view.
///
/// # Safety
///
/// Must be called before any root view is created, and only once.
#[unsafe(no_mangle)]
pub extern "C" fn krabik_ui_dsl_example_install() {
    ShowcaseApp::install();
}

/// JNI entry point called by the Android host before creating the root view.
///
/// # Safety
///
/// Must be called before any root view is created, and only once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_example_krabik_1ui_1dsl_ExampleBridge_install<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {
    ShowcaseApp::install();
}

/// The app-level behaviour: navigation, overlays, chrome and routing to the
/// examples. Each example tests its own state in its file.
#[cfg(test)]
mod tests {
    use super::*;
    use examples::bottom_sheet::BottomSheetMsg;
    use examples::checklist::ChecklistMsg;
    use examples::dialog::DialogMsg;
    use examples::scaffold::ScaffoldMsg;
    use krabik_ui_dsl::navigation::ScreenTransition;

    fn app() -> ShowcaseApp {
        ShowcaseApp::new()
    }

    /// The native chrome of a screen: the scaffold at its root.
    fn chrome(app: &ShowcaseApp, key: &str) -> krabik_ui_dsl::scaffold::Chrome {
        app.screen(key)
            .expect("screen")
            .chrome()
            .cloned()
            .expect("a scaffold")
    }

    #[test]
    fn starts_on_the_widget_catalog() {
        let app = app();
        assert_eq!(app.stack, vec!["home"]);
        assert_eq!(app.navigation().unwrap().routes.len(), 1);
        assert!(app.screen("home").is_some());
    }

    #[test]
    fn every_catalog_entry_opens_a_screen_with_its_title() {
        let app = app();
        for (_, entries) in catalog::CATALOG {
            for entry in *entries {
                let catalog::Action::Open(key) = entry.action else {
                    continue;
                };
                assert!(app.screen(key).is_some(), "missing screen {key}");
                let bar = chrome(&app, key).app_bar.expect("app bar");
                assert_eq!(bar.title, entry.label);
            }
        }
        for (key, _) in transitions::SCREENS {
            assert!(app.screen(key).is_some(), "missing screen {key}");
        }
    }

    #[test]
    fn page_actions_push_and_back_pops() {
        let mut app = app();
        app.update(Msg::Open("radio-group"));
        assert_eq!(app.stack, vec!["home", "radio-group"]);
        app.update(Msg::Open("radio-group"));
        assert_eq!(app.stack, vec!["home", "radio-group"]);
        // Leaving a screen is the stack's own back message.
        assert!(app.navigation().unwrap().on_back.is_set());
        assert_eq!(app.back(), None);
        app.update(Msg::Back);
        assert_eq!(app.stack, vec!["home"]);
        app.update(Msg::Open("checklist"));
        app.update(Msg::Open("home"));
        assert_eq!(app.stack, vec!["home"]);
    }

    #[test]
    fn unknown_pages_are_ignored_and_back_at_home_is_unhandled() {
        let mut app = app();
        app.update(Msg::Open("unknown"));
        assert_eq!(app.stack, vec!["home"]);
        assert_eq!(app.back(), None);
    }

    #[test]
    fn the_page_transitions_buttons_push_their_screens() {
        let mut app = app();
        app.update(Msg::Open("transitions"));
        app.update(Msg::Example(ExampleMsg::Transitions(TransitionsMsg::Open(
            "transition-fade",
        ))));
        assert_eq!(app.stack, vec!["home", "transitions", "transition-fade"]);
    }

    #[test]
    fn demo_screens_choose_their_native_transition() {
        let mut app = app();
        for (key, transition) in [
            ("transition-fade", ScreenTransition::Fade),
            ("transition-none", ScreenTransition::None),
            ("text", ScreenTransition::Slide),
        ] {
            app.stack = vec!["home", key];
            let nav = app.navigation().expect("navigation");
            assert_eq!(nav.routes.last().unwrap().transition, transition);
        }
    }

    #[test]
    fn dialog_and_sheet_open_and_close() {
        let mut app = app();
        assert!(app.dialog().is_none());
        assert!(app.sheet().is_none());
        app.update(Msg::Example(ExampleMsg::Dialog(DialogMsg::Open)));
        let dialog = app.dialog().expect("dialog");
        assert_eq!(dialog.title, "Delete task?");
        assert!(dialog.is_cancelable());
        app.update(app.back().expect("back is handled"));
        assert!(app.dialog().is_none());
        app.update(Msg::Example(ExampleMsg::BottomSheet(
            BottomSheetMsg::OpenSheet,
        )));
        assert!(app.sheet().expect("sheet").on_dismiss.is_set());
        app.update(app.back().expect("back is handled"));
        assert!(app.sheet().is_none());
    }

    #[test]
    fn back_closes_the_choices_before_the_sheet_under_them() {
        let mut app = app();
        app.update(Msg::Open("bottom-sheet"));
        for msg in [BottomSheetMsg::OpenSheet, BottomSheetMsg::OpenChoices] {
            app.update(Msg::Example(ExampleMsg::BottomSheet(msg)));
        }
        assert_eq!(app.dialog().expect("choices").title, "Choose a label");
        app.update(Msg::Back);
        assert!(app.dialog().is_none());
        assert!(app.sheet().is_some());
        app.update(Msg::Back);
        assert!(app.sheet().is_none());
        assert_eq!(app.stack, vec!["home", "bottom-sheet"]);
        app.update(Msg::Back);
        assert_eq!(app.stack, vec!["home"]);
    }

    #[test]
    fn the_bottom_navigation_screen_declares_its_bar() {
        let app = app();
        assert!(chrome(&app, "home").bottom_navigation.is_none());
        let screen = chrome(&app, "bottom-navigation");
        let bar = screen.bottom_navigation.as_ref().expect("bar");
        assert_eq!(bar.items.len(), 3);
        assert!(bar.on_select.is_set());
    }

    #[test]
    fn toolbar_screen_exposes_native_actions() {
        let toolbar = chrome(&app(), "toolbar").app_bar.expect("app bar");
        assert_eq!(toolbar.title, "Toolbar");
        assert_eq!(
            toolbar.subtitle.as_deref(),
            Some("Host-level native chrome")
        );
        // Two buttons on the bar and two lines in its "more" menu.
        let in_menu: Vec<bool> = toolbar
            .actions
            .iter()
            .map(|action| action.in_menu)
            .collect();
        assert_eq!(in_menu, [false, false, true, true]);
    }

    #[test]
    fn the_scaffold_page_adds_items_and_undoes_them_from_the_snackbar() {
        let mut app = app();
        let send = |app: &mut ShowcaseApp, msg| {
            app.update(Msg::Example(ExampleMsg::Scaffold(msg)));
        };
        let screen = chrome(&app, "scaffold");
        assert!(screen.floating_action_button.is_some());
        assert!(screen.snackbar.is_none());

        send(&mut app, ScaffoldMsg::Add);
        send(&mut app, ScaffoldMsg::Add);
        let snackbar = chrome(&app, "scaffold").snackbar.expect("snackbar");
        assert_eq!(snackbar.message, "Added item 2");

        send(&mut app, ScaffoldMsg::Undo);
        assert!(chrome(&app, "scaffold").snackbar.is_none());

        // A snackbar that times out keeps the item.
        send(&mut app, ScaffoldMsg::Add);
        send(&mut app, ScaffoldMsg::SnackbarGone);
        assert!(chrome(&app, "scaffold").snackbar.is_none());
    }

    #[test]
    fn the_drawer_follows_state_and_picks_a_section() {
        let mut app = app();
        let drawer = |app: &ShowcaseApp| chrome(app, "scaffold").drawer.expect("drawer");
        assert!(!drawer(&app).open);

        app.update(Msg::Example(ExampleMsg::Scaffold(ScaffoldMsg::Drawer(
            true,
        ))));
        assert!(drawer(&app).open);

        app.update(Msg::Example(ExampleMsg::Scaffold(ScaffoldMsg::Go(2))));
        assert_eq!(drawer(&app).selected, Some(2));
        assert!(!drawer(&app).open);
        // Other screens have no drawer.
        assert!(chrome(&app, "home").drawer.is_none());
    }

    #[test]
    fn checklist_screen_delegates_its_events() {
        let mut app = app();
        app.update(Msg::Open("checklist"));
        assert_eq!(app.stack.last(), Some(&"checklist"));
        app.update(Msg::Example(ExampleMsg::Checklist(ChecklistMsg::SetTask(
            1, true,
        ))));
        let screen = format!("{:?}", app.screen("checklist").expect("screen"));
        assert!(screen.contains("2 of 3 tasks done"), "{screen}");
    }

    #[test]
    fn the_environment_page_picks_the_app_theme() {
        use krabik_ui_dsl::ui::ThemeMode;
        let mut app = app();
        assert_eq!(app.theme(), Theme::DEFAULT.mode(ThemeMode::System));
        app.update(Msg::Example(ExampleMsg::Environment(
            examples::environment::EnvironmentMsg::Appearance(2),
        )));
        assert_eq!(app.theme(), Theme::DEFAULT.mode(ThemeMode::Dark));
    }

    #[test]
    fn the_clock_runs_only_while_it_is_on() {
        use examples::async_work::AsyncMsg;
        let mut app = app();
        assert!(app.subscriptions().is_empty());
        app.update(Msg::Example(ExampleMsg::Async(AsyncMsg::Clock(true))));
        assert_eq!(app.subscriptions().len(), 1);
    }
}
