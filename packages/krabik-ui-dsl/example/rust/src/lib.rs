//! A widget showcase built with the UI DSL.
//!
//! The home screen lists every widget; each entry opens a native navigation
//! screen that demonstrates that widget in isolation. The application publishes
//! its route stack through [`App::navigation`] and builds each screen through
//! [`App::screen`]; the platform supplies the native navigation controller.
//!
//! The app is a normal Rust crate that depends on [`krabik_ui_dsl`], implements
//! [`App`], and registers itself through [`set_app_factory`]. The iOS shell in
//! `../ios` links it and the Android shell in `../android` loads its cdylib.

use std::sync::Arc;
use std::time::Duration;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{App, Component, Environment, set_app_factory};
use krabik_ui_dsl::command::{Command, Subscription};
use krabik_ui_dsl::navigation::{Navigation, Route, ScreenTransition};
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{
    ColorScheme, DatePickerValue, DateValue, Icon, Theme, ThemeMode, TimeValue, Widget,
};

/// How long the Async page's pretend request takes.
const LOAD_TIME: Duration = Duration::from_millis(2500);
/// How long a pull-to-refresh on the Pull to refresh page takes.
const REFRESH_TIME: Duration = Duration::from_millis(1200);

mod checklist;
mod pages;
mod plugins_demo;
mod widgets_demo;

use checklist::Checklist;

/// Which container on the Pull to refresh page is being refreshed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshTarget {
    Scroll,
    List,
}

/// Everything that can happen in the showcase.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// Opens the screen with this key; `home` returns to the catalog.
    Open(&'static str),
    /// The Scaffold page's floating action button added an item.
    FabAdd,
    /// The snackbar's Undo took the last item back.
    FabUndo,
    /// The snackbar went away by itself.
    SnackbarGone,
    /// The drawer was opened or closed.
    Drawer(bool),
    /// A drawer section was picked.
    DrawerGo(usize),
    /// The Async page asked for its items; they arrive later as `Loaded`.
    Load,
    /// The background work finished with this many items.
    Loaded(u32),
    /// The clock on the Async page was switched on or off.
    Clock(bool),
    /// One second passed while the clock was on.
    Tick,
    /// The system or toolbar back action.
    Back,
    /// Something happened on the checklist screen, a component of its own.
    Checklist(checklist::Msg),

    Name(String),
    SubmitName,
    Tap,
    ResetTaps,
    /// The device's language or appearance, at startup and when it changes.
    Environment(Environment),
    /// The user pulled a container down on the Pull to refresh page.
    Refresh(RefreshTarget),
    /// The refresh that pull started has finished.
    Refreshed(RefreshTarget),
    /// The Environment page's choice: follow the device, light or dark.
    Appearance(usize),
    /// A container on the Container page was tapped.
    ContainerTap(&'static str),
    /// The button inside the tappable card.
    ContainerMute,
    Progress(f32),
    RecycledTap,
    RecycledShuffle,
    ToggleAnimations,
    ToggleDecoration,
    AddCard,
    RemoveCard,
    RunCurves,
    /// A button that exists only to show a style.
    Noop,
    /// A native toolbar item was tapped.
    Toolbar(&'static str),
    OpenDialog,
    CloseDialog,
    OpenSheet,
    CloseSheet,
    /// Shows or hides the extra rows of the sheet, which changes its height.
    SheetMore,
    /// Opens the alert with more choices than an alert has button slots.
    OpenChoices,
    /// One of those choices was made.
    Choose(&'static str),
    CloseChoices,

    Notifications(bool),
    Wifi(bool),
    Bluetooth(bool),
    Radio(usize),
    Size(usize),
    Date(DatePickerValue),
    InlineDate(DatePickerValue),
    RangeDate(DatePickerValue),
    Time(DatePickerValue),
    DateTime(DatePickerValue),
    Tab(usize),
    Page(usize),
    TabsView(usize),
    BottomDest(usize),
    Volume(f32),
    Stepped(f32),
    /// A message of the pages in `widgets_demo`.
    Widgets(widgets_demo::WidgetsMsg),
    /// A message of the plugins page.
    Plugins(plugins_demo::PluginsMsg),
}

/// The state of the showcase application.
pub struct ShowcaseApp {
    /// The native navigation stack, starting at `home`.
    stack: Vec<&'static str>,
    /// The checklist demo, which has its own state.
    checklist: Checklist,
    /// The layout additions and the assembled widgets, with their state.
    widgets: widgets_demo::WidgetsDemo,
    /// The plugins page, with its state.
    plugins: plugins_demo::PluginsDemo,
    name: String,
    submitted: String,
    taps: i64,
    /// The Container page: what was tapped last, how often, and the state
    /// of the button inside the card.
    container_last: Option<&'static str>,
    container_taps: usize,
    container_muted: bool,
    /// The Pull to refresh page: the container being refreshed, and how
    /// often each has been. The list starts at one page of rows.
    refreshing: Option<RefreshTarget>,
    refresh_scroll_count: usize,
    refresh_list_count: usize,
    /// What the device last reported; shown on the Environment page.
    language: String,
    locale: String,
    color_scheme: ColorScheme,
    /// The appearance chosen on the Environment page.
    appearance: ThemeMode,
    notifications: bool,
    wifi: bool,
    bluetooth: bool,
    radio_choice: usize,
    size_choice: usize,
    animations: bool,
    decoration_alt: bool,
    cards: usize,
    curves_alt: bool,
    pager_page: usize,
    tabs_view: usize,
    bottom_dest: usize,
    toolbar_taps: usize,
    toolbar_last: String,
    date: DateValue,
    inline_date: DateValue,
    time: TimeValue,
    date_time_date: DateValue,
    date_time: TimeValue,
    range_date: DateValue,
    tab: usize,
    volume: f32,
    stepped: f32,
    progress: f32,
    list_items: Arc<Vec<String>>,
    recycled_items: Arc<Vec<String>>,
    recycled_taps: usize,
    recycled_alt: bool,
    dialog_open: bool,
    sheet_open: bool,
    /// Whether the sheet shows its extra rows.
    sheet_more: bool,
    /// The alert with four choices, and the one that was picked.
    choices_open: bool,
    label: Option<&'static str>,
    /// The Scaffold page: items added with the floating action button.
    scaffold_items: u32,
    scaffold_snackbar: bool,
    /// The Async page: whether a load is running, what the last one
    /// returned, and the clock.
    loading: bool,
    loaded: Option<u32>,
    clock_on: bool,
    ticks: u32,
    drawer_open: bool,
    drawer_section: usize,
}

impl ShowcaseApp {
    /// Creates the showcase on its home page.
    pub fn new() -> Self {
        Self {
            stack: vec!["home"],
            checklist: Checklist::new(),
            widgets: widgets_demo::WidgetsDemo::new(),
            plugins: plugins_demo::PluginsDemo::new(),
            name: String::new(),
            submitted: String::new(),
            taps: 0,
            container_last: None,
            container_taps: 0,
            container_muted: false,
            refreshing: None,
            refresh_scroll_count: 0,
            refresh_list_count: 1,
            language: String::new(),
            locale: String::new(),
            color_scheme: ColorScheme::Light,
            appearance: ThemeMode::System,
            notifications: false,
            wifi: true,
            bluetooth: false,
            radio_choice: 1,
            size_choice: 1,
            animations: true,
            decoration_alt: true,
            cards: 2,
            curves_alt: false,
            pager_page: 0,
            tabs_view: 0,
            bottom_dest: 0,
            toolbar_taps: 0,
            toolbar_last: String::new(),
            date: DateValue::new(2026, 11, 12),
            inline_date: DateValue::new(2026, 11, 12),
            time: TimeValue::new(10, 30),
            date_time_date: DateValue::new(2026, 11, 12),
            date_time: TimeValue::new(10, 30),
            range_date: DateValue::new(2026, 6, 15),
            tab: 0,
            volume: 40.0,
            stepped: 30.0,
            progress: 0.4,
            list_items: Arc::new(
                (1..=200)
                    .map(|index| format!("Windowed row {index}"))
                    .collect(),
            ),
            recycled_items: Arc::new(
                (1..=1000)
                    .map(|index| format!("Recycled row {index}"))
                    .collect(),
            ),
            recycled_taps: 0,
            recycled_alt: false,
            dialog_open: false,
            sheet_open: false,
            sheet_more: false,
            choices_open: false,
            label: None,
            scaffold_items: 0,
            scaffold_snackbar: false,
            loading: false,
            loaded: None,
            clock_on: false,
            ticks: 0,
            drawer_open: false,
            drawer_section: 0,
        }
    }

    /// Registers the showcase as the global application factory.
    ///
    /// The host shell calls this once at startup, before creating the root
    /// view; the framework has no application until one is registered.
    pub fn install() {
        set_app_factory(Self::new);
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
        pages::home()
    }

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Open("home") => self.stack.truncate(1),
            Msg::Open(key) => {
                // Only real screens are pushed, and never twice in a row.
                if self.stack.last() != Some(&key) && pages::screen(self, key).is_some() {
                    self.stack.push(key);
                }
            }
            // Back closes whatever is on top: the dialog, the sheet, a screen.
            Msg::Back => {
                if self.choices_open {
                    self.choices_open = false;
                } else if self.dialog_open {
                    self.dialog_open = false;
                } else if self.sheet_open {
                    self.sheet_open = false;
                } else if self.stack.len() > 1 {
                    self.stack.pop();
                }
            }
            // A child component's commands are lifted like its messages.
            Msg::Checklist(msg) => return self.checklist.update(msg).map(Msg::Checklist),

            // Slow work never runs here: `update` is on the UI thread. It is
            // described as a command, runs on another thread, and its result
            // comes back as `Loaded`.
            Msg::Load => {
                if self.loading {
                    return Command::none();
                }
                self.loading = true;
                let round = self.loaded.map_or(1, |_| 2);
                return Command::perform(move || {
                    std::thread::sleep(LOAD_TIME);
                    Msg::Loaded(3 * round)
                });
            }
            Msg::Loaded(items) => {
                self.loading = false;
                self.loaded = Some(items);
            }
            Msg::Clock(on) => self.clock_on = on,
            Msg::Tick => self.ticks += 1,

            Msg::Name(name) => {
                self.name = name;
                self.submitted.clear();
            }
            Msg::SubmitName => self.submitted = self.name.clone(),
            Msg::Tap => self.taps += 1,
            Msg::ResetTaps => self.taps = 0,
            Msg::ContainerTap(name) => {
                self.container_last = Some(name);
                self.container_taps += 1;
            }
            Msg::ContainerMute => self.container_muted = !self.container_muted,
            // The indicator shows while `refreshing` names the container;
            // the work itself is a command, like any other.
            Msg::Refresh(target) => {
                if self.refreshing.is_some() {
                    return Command::none();
                }
                self.refreshing = Some(target);
                return Command::perform(move || {
                    std::thread::sleep(REFRESH_TIME);
                    Msg::Refreshed(target)
                });
            }
            Msg::Refreshed(target) => {
                self.refreshing = None;
                match target {
                    RefreshTarget::Scroll => self.refresh_scroll_count += 1,
                    RefreshTarget::List => self.refresh_list_count += 1,
                }
            }
            Msg::Appearance(index) => {
                self.appearance = match index {
                    1 => ThemeMode::Light,
                    2 => ThemeMode::Dark,
                    _ => ThemeMode::System,
                };
            }
            Msg::Environment(environment) => {
                self.language = environment.language();
                self.locale = environment.locale;
                self.color_scheme = environment.color_scheme;
            }
            Msg::Progress(value) => self.progress = value,
            Msg::RecycledTap => self.recycled_taps += 1,
            Msg::RecycledShuffle => self.recycled_alt = !self.recycled_alt,
            Msg::ToggleAnimations => self.animations = !self.animations,
            Msg::ToggleDecoration => self.decoration_alt = !self.decoration_alt,
            Msg::AddCard => self.cards = (self.cards + 1).min(4),
            Msg::RemoveCard => self.cards = self.cards.saturating_sub(1),
            Msg::RunCurves => self.curves_alt = !self.curves_alt,
            Msg::Noop => {}
            Msg::Toolbar(item) => {
                self.toolbar_taps += 1;
                self.toolbar_last = item.to_string();
            }
            Msg::OpenDialog => self.dialog_open = true,
            Msg::CloseDialog => self.dialog_open = false,
            Msg::FabAdd => {
                self.scaffold_items += 1;
                self.scaffold_snackbar = true;
            }
            Msg::FabUndo => {
                self.scaffold_items = self.scaffold_items.saturating_sub(1);
                self.scaffold_snackbar = false;
            }
            Msg::SnackbarGone => self.scaffold_snackbar = false,
            Msg::Drawer(open) => self.drawer_open = open,
            Msg::DrawerGo(index) => {
                self.drawer_section = index.min(pages::DRAWER_SECTIONS.len() - 1);
                self.drawer_open = false;
            }
            Msg::OpenSheet => self.sheet_open = true,
            Msg::CloseSheet => {
                self.sheet_open = false;
                self.sheet_more = false;
            }
            Msg::SheetMore => self.sheet_more = !self.sheet_more,
            Msg::OpenChoices => self.choices_open = true,
            Msg::Choose(label) => {
                self.label = Some(label);
                self.choices_open = false;
            }
            Msg::CloseChoices => self.choices_open = false,

            Msg::Notifications(on) => self.notifications = on,
            Msg::Wifi(on) => self.wifi = on,
            Msg::Bluetooth(on) => self.bluetooth = on,
            Msg::Radio(index) => self.radio_choice = index.min(2),
            Msg::Size(index) => self.size_choice = index.min(2),
            Msg::Date(value) => self.date = value.date().unwrap_or(self.date),
            Msg::InlineDate(value) => self.inline_date = value.date().unwrap_or(self.inline_date),
            Msg::RangeDate(value) => self.range_date = value.date().unwrap_or(self.range_date),
            Msg::Time(value) => self.time = value.time().unwrap_or(self.time),
            Msg::DateTime(value) => {
                self.date_time_date = value.date().unwrap_or(self.date_time_date);
                self.date_time = value.time().unwrap_or(self.date_time);
            }
            Msg::Tab(index) => self.tab = index.min(2),
            Msg::Page(index) => self.pager_page = index.min(2),
            Msg::TabsView(index) => self.tabs_view = index.min(2),
            Msg::BottomDest(index) => self.bottom_dest = index.min(2),
            Msg::Volume(value) => self.volume = value,
            Msg::Stepped(value) => self.stepped = value,
            Msg::Widgets(message) => return self.widgets.update(message).map(Msg::Widgets),
            Msg::Plugins(message) => return self.plugins.update(message).map(Msg::Plugins),
        }
        Command::none()
    }
}

impl App for ShowcaseApp {
    /// The framework's colours, in the mode chosen on the Environment page.
    fn theme(&self) -> Theme {
        Theme::DEFAULT.mode(self.appearance)
    }

    fn environment_changed(&self, environment: &Environment) -> Option<Msg> {
        Some(Msg::Environment(environment.clone()))
    }

    /// The clock ticks only while it is switched on. The runtime starts and
    /// stops the timer by comparing this list after every message, and
    /// pauses it while the app is in the background.
    fn subscriptions(&self) -> Vec<Subscription<Msg>> {
        if self.clock_on {
            vec![Subscription::every("clock", Duration::from_secs(1), || {
                Msg::Tick
            })]
        } else {
            Vec::new()
        }
    }

    fn navigation(&self) -> Option<Navigation<Self::Msg>> {
        let routes = self.stack.iter().map(|key| {
            Route::new(*key).transition(match *key {
                "transition-fade" => ScreenTransition::Fade,
                "transition-none" => ScreenTransition::None,
                _ => ScreenTransition::Slide,
            })
        });
        // Back leaves the top screen; on the catalog the platform leaves
        // the app.
        Some(Navigation::new(routes).on_back(Msg::Back))
    }

    fn screen(&self, key: &str) -> Option<Widget<Msg>> {
        let body = pages::screen(self, key)?;
        let mut app_bar = AppBar::new(pages::title(key));
        if key == "toolbar" {
            app_bar = app_bar
                .subtitle("Host-level native chrome")
                .back_title("Back")
                .action("Refresh", Msg::Toolbar("Refresh"))
                .action_with_icon(
                    "Save",
                    Icon::new().drawable("ic_save").sf("square.and.arrow.down"),
                    Msg::Toolbar("Save"),
                )
                .menu_item("Settings", Msg::Toolbar("Settings"))
                .menu_item("Help", Msg::Toolbar("Help"));
        }
        let scaffold = Scaffold::new().app_bar(app_bar).body(body);
        Some(
            match key {
                "bottom-navigation" => scaffold.bottom_navigation(pages::bottom_navigation(self)),
                "scaffold" => pages::scaffold_chrome(self, scaffold),
                _ => scaffold,
            }
            .into(),
        )
    }

    fn dialog(&self) -> Option<Dialog<Msg>> {
        if self.choices_open {
            return Some(pages::choices());
        }
        self.dialog_open.then(pages::dialog)
    }

    fn sheet(&self) -> Option<BottomSheet<Msg>> {
        self.sheet_open.then(|| pages::sheet(self))
    }

    /// Back first closes whatever is open on top of the screen, also on the
    /// catalog. Leaving a screen is `Navigation::on_back`.
    fn back(&self) -> Option<Msg> {
        (self.choices_open || self.dialog_open || self.sheet_open).then_some(Msg::Back)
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

#[cfg(test)]
mod tests {
    use super::*;
    use krabik_ui_dsl::widgets::LeafWidget;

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
        assert_eq!(app.size_choice, 1);
        assert_eq!(app.volume, 40.0);
    }

    #[test]
    fn page_actions_push_and_back_pops() {
        let mut app = app();
        app.update(Msg::Open("radio-group"));
        assert_eq!(app.stack, vec!["home", "radio-group"]);
        assert!(app.screen("radio-group").is_some());
        app.update(Msg::Open("radio-group"));
        // Leaving a screen is the stack's own back message.
        assert!(app.navigation().unwrap().on_back.is_set());
        assert_eq!(app.back(), None);
        app.update(Msg::Back);
        assert_eq!(app.stack, vec!["home"]);
        app.update(Msg::Open("checklist"));
        assert!(app.screen("checklist").is_some());
    }

    #[test]
    fn dialog_and_sheet_open_and_close() {
        let mut app = app();
        assert!(app.dialog().is_none());
        assert!(app.sheet().is_none());
        app.update(Msg::OpenDialog);
        let dialog = app.dialog().expect("dialog");
        assert_eq!(dialog.title, "Delete task?");
        assert!(dialog.is_cancelable());
        app.update(Msg::CloseDialog);
        assert!(app.dialog().is_none());
        app.update(Msg::OpenSheet);
        assert!(app.sheet().expect("sheet").on_dismiss.is_set());
        app.update(app.back().expect("back is handled"));
        assert!(app.sheet().is_none());
    }

    #[test]
    fn the_bottom_navigation_screen_declares_its_bar() {
        let mut app = app();
        app.update(Msg::Open("bottom-navigation"));
        assert!(chrome(&app, "home").bottom_navigation.is_none());
        let screen = chrome(&app, "bottom-navigation");
        let bar = screen.bottom_navigation.as_ref().expect("bar");
        assert_eq!(bar.items.len(), 3);
        assert!(bar.on_select.is_set());
    }

    #[test]
    fn unknown_pages_are_ignored_and_back_at_home_is_unhandled() {
        let mut app = app();
        app.update(Msg::Open("unknown"));
        assert_eq!(app.back(), None);
    }

    #[test]
    fn radio_group_updates_the_selection() {
        let mut app = app();
        app.update(Msg::Size(2));
        assert_eq!(app.size_choice, 2);
        app.update(Msg::Size(2));
        app.update(Msg::Size(9));
    }

    #[test]
    fn stepped_slider_keeps_the_snapped_value_from_the_dsl() {
        let mut app = app();
        app.update(Msg::Stepped(70.0));
        assert_eq!(app.stepped, 70.0);
    }

    #[test]
    fn date_pickers_update_their_dates() {
        let mut app = app();
        app.update(Msg::Date(DatePickerValue::Date(DateValue::new(2027, 1, 2))));
        assert_eq!(app.date, DateValue::new(2027, 1, 2));
        app.update(Msg::InlineDate(DatePickerValue::Date(DateValue::new(
            2027, 3, 4,
        ))));
        assert_eq!(app.inline_date, DateValue::new(2027, 3, 4));
    }

    #[test]
    fn time_and_range_pickers_update_their_values() {
        let mut app = app();
        app.update(Msg::Time(DatePickerValue::Time(TimeValue::new(9, 45))));
        assert_eq!(app.time, TimeValue::new(9, 45));
        app.update(Msg::DateTime(DatePickerValue::DateTime {
            date: DateValue::new(2027, 2, 3),
            time: TimeValue::new(18, 15),
        }));
        assert_eq!(app.date_time_date, DateValue::new(2027, 2, 3));
        assert_eq!(app.date_time, TimeValue::new(18, 15));
        app.update(Msg::RangeDate(DatePickerValue::Date(DateValue::new(
            2026, 8, 1,
        ))));
        assert_eq!(app.range_date, DateValue::new(2026, 8, 1));
    }

    #[test]
    fn tabs_page_contains_both_tab_bars() {
        let element = pages::screen(&app(), "tabs").expect("tabs page");
        let tree = krabik_ui_dsl::tree::build(&element);
        let bars: Vec<_> = krabik_ui_dsl::tree::preorder(&tree)
            .into_iter()
            .filter(|node| {
                matches!(
                    node.kind,
                    krabik_ui_dsl::tree::NodeKind::Leaf(LeafWidget::TabBar(_))
                )
            })
            .collect();
        assert_eq!(bars.len(), 2);
        for bar in bars {
            let krabik_ui_dsl::tree::NodeKind::Leaf(LeafWidget::TabBar(props)) = &bar.kind else {
                continue;
            };
            assert!(!props.tabs.is_empty());
        }
    }

    #[test]
    fn tab_bar_updates_the_selected_tab() {
        let mut app = app();
        app.update(Msg::Tab(2));
        assert_eq!(app.tab, 2);
        app.update(Msg::Tab(2));
        app.update(Msg::Tab(9));
    }

    #[test]
    fn animations_toggle() {
        let mut app = app();
        assert!(app.animations);
        app.update(Msg::ToggleAnimations);
        assert!(!app.animations);
        app.update(Msg::ToggleAnimations);
        assert!(app.animations);

        assert!(app.decoration_alt);
        app.update(Msg::ToggleDecoration);
        assert!(!app.decoration_alt);

        assert!(!app.curves_alt);
        app.update(Msg::RunCurves);
        assert!(app.curves_alt);

        assert_eq!(app.cards, 2);
        app.update(Msg::AddCard);
        app.update(Msg::AddCard);
        assert_eq!(app.cards, 4);
        app.update(Msg::AddCard);
        app.update(Msg::RemoveCard);
        assert_eq!(app.cards, 3);
    }

    #[test]
    fn animation_pages_are_registered() {
        let app = app();
        for key in [
            "animations",
            "animation-decoration",
            "animation-enter-exit",
            "animation-curves",
            "transitions",
            "transition-slide",
            "transition-fade",
            "transition-none",
            "bottom-sheet",
            "pager",
            "tabs-view",
            "bottom-navigation",
            "toolbar",
            "layout-extras",
            "pieces",
            "composed-inputs",
            "grid",
            "menus",
            "plugins",
            "list-gestures",
            "gestures",
        ] {
            assert!(pages::screen(&app, key).is_some(), "missing page {key}");
            assert!(pages::screen_key(&format!("page:{key}")).is_some());
        }
    }

    #[test]
    fn container_widgets_update_their_state() {
        let mut app = app();
        app.update(Msg::Page(2));
        assert_eq!(app.pager_page, 2);
        app.update(Msg::TabsView(1));
        assert_eq!(app.tabs_view, 1);
        app.update(Msg::BottomDest(2));
        assert_eq!(app.bottom_dest, 2);
        app.update(Msg::Toolbar("Refresh"));
        assert_eq!(app.toolbar_taps, 1);
        assert_eq!(app.toolbar_last, "Refresh");
        app.update(Msg::Toolbar("Save"));
        assert_eq!(app.toolbar_taps, 2);
        assert_eq!(app.toolbar_last, "Save");
    }

    #[test]
    fn tabs_view_selection_updates_the_existing_tree() {
        use krabik_ui_dsl::measure::ApproximateMeasure;
        use krabik_ui_dsl::render::Op;
        use krabik_ui_dsl::runtime::Runtime;
        use krabik_ui_dsl::tree::NodeKind;

        let mut app = app();
        app.stack = vec!["home", "tabs-view"];
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let viewport = krabik_ui_dsl::geometry::Size::new(390.0, 800.0);
        runtime.update(
            &pages::screen(&app, "tabs-view").expect("tabs page"),
            viewport,
        );
        app.update(Msg::TabsView(1));
        let update = runtime.update(
            &pages::screen(&app, "tabs-view").expect("tabs page"),
            viewport,
        );
        let pager = krabik_ui_dsl::tree::preorder(runtime.tree())
            .into_iter()
            .find(|node| matches!(node.kind, NodeKind::Pager(_)))
            .expect("pager");
        let NodeKind::Pager(props) = &pager.kind else {
            unreachable!()
        };
        assert_eq!(props.selected, 1);
        // The pager is updated in place: nothing is torn down and rebuilt.
        assert!(update.ops.iter().any(|op| matches!(
            op,
            Op::Update(node) if matches!(&node.kind, NodeKind::Pager(p) if p.selected == 1)
        )));
        assert!(
            !update
                .ops
                .iter()
                .any(|op| matches!(op, Op::Create(_) | Op::Remove { .. }))
        );
        assert!(update.ops.iter().any(|op| matches!(
            op,
            Op::Update(node) if matches!(&node.kind, NodeKind::Leaf(LeafWidget::TabBar(p)) if p.selected == 1)
        )));
    }

    #[test]
    fn tabs_view_selection_reaches_the_pager() {
        let mut app = app();
        app.stack = vec!["home", "tabs-view"];
        app.update(Msg::TabsView(1));
        let element = pages::screen(&app, "tabs-view").expect("tabs page");
        let tree = krabik_ui_dsl::tree::build(&element);
        let pager = krabik_ui_dsl::tree::preorder(&tree)
            .into_iter()
            .find(|node| matches!(node.kind, krabik_ui_dsl::tree::NodeKind::Pager(_)))
            .expect("pager");
        let krabik_ui_dsl::tree::NodeKind::Pager(props) = &pager.kind else {
            unreachable!()
        };
        assert_eq!(props.pages, 3);
        assert_eq!(props.selected, 1);
    }

    #[test]
    fn toolbar_screen_exposes_native_actions() {
        let mut app = app();
        app.stack = vec!["home", "toolbar"];
        let toolbar = chrome(&app, "toolbar").app_bar.expect("app bar");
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
    fn styling_page_contains_a_disabled_control() {
        let element = pages::screen(&app(), "styling").expect("styling page");
        let tree = krabik_ui_dsl::tree::build(&element);
        assert!(
            krabik_ui_dsl::tree::preorder(&tree)
                .into_iter()
                .any(|node| node.style.enabled == Some(false))
        );
    }

    #[test]
    fn demo_screens_choose_their_native_transition() {
        let mut app = app();
        app.stack = vec!["home", "transition-fade"];
        let nav = app.navigation().expect("navigation");
        assert_eq!(
            nav.routes.last().unwrap().transition,
            ScreenTransition::Fade
        );

        app.stack = vec!["home", "transition-none"];
        let nav = app.navigation().expect("navigation");
        assert_eq!(
            nav.routes.last().unwrap().transition,
            ScreenTransition::None
        );

        app.stack = vec!["home", "text"];
        let nav = app.navigation().expect("navigation");
        assert_eq!(
            nav.routes.last().unwrap().transition,
            ScreenTransition::Slide
        );
    }

    #[test]
    fn controls_update_their_state() {
        let mut app = app();
        app.update(Msg::Tap);
        assert_eq!(app.taps, 1);
        app.update(Msg::ResetTaps);
        assert_eq!(app.taps, 0);
        app.update(Msg::Wifi(false));
        assert!(!app.wifi);
        app.update(Msg::Radio(2));
        assert_eq!(app.radio_choice, 2);
        app.update(Msg::Progress(1.0));
        assert_eq!(app.progress, 1.0);
    }

    #[test]
    fn text_field_tracks_typing_and_submission() {
        let mut app = app();
        app.update(Msg::Name("Ada".to_string()));
        assert_eq!(app.name, "Ada");
        app.update(Msg::SubmitName);
        assert_eq!(app.submitted, "Ada");
    }

    #[test]
    fn checklist_screen_delegates_its_events() {
        let mut app = app();
        app.update(Msg::Open("checklist"));
        assert_eq!(app.stack.last(), Some(&"checklist"));
        app.update(Msg::Checklist(checklist::Msg::SetTask(1, true)));
        assert!(app.checklist.summary().contains("2 of 3 tasks done"));
    }

    #[test]
    fn the_scaffold_page_adds_items_and_undoes_them_from_the_snackbar() {
        let mut app = app();
        app.update(Msg::Open("scaffold"));
        let screen = chrome(&app, "scaffold");
        assert!(screen.floating_action_button.is_some());
        assert!(screen.snackbar.is_none());

        app.update(Msg::FabAdd);
        app.update(Msg::FabAdd);
        let snackbar = chrome(&app, "scaffold").snackbar.expect("snackbar");
        assert_eq!(snackbar.message, "Added item 2");

        app.update(Msg::FabUndo);
        assert_eq!(app.scaffold_items, 1);
        assert!(chrome(&app, "scaffold").snackbar.is_none());

        // A snackbar that times out keeps the item.
        app.update(Msg::FabAdd);
        app.update(Msg::SnackbarGone);
        assert_eq!(app.scaffold_items, 2);
        assert!(chrome(&app, "scaffold").snackbar.is_none());
    }

    #[test]
    fn the_drawer_follows_state_and_picks_a_section() {
        let mut app = app();
        app.update(Msg::Open("scaffold"));
        let drawer = |app: &ShowcaseApp| chrome(app, "scaffold").drawer.expect("drawer");
        assert!(!drawer(&app).open);

        app.update(Msg::Drawer(true));
        assert!(drawer(&app).open);

        app.update(Msg::DrawerGo(2));
        assert_eq!(drawer(&app).selected, Some(2));
        assert!(!drawer(&app).open);
        // Other screens have no drawer.
        assert!(chrome(&app, "home").drawer.is_none());
    }
}
