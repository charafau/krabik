//! Every example of the showcase, one file each.
//!
//! An example file holds its own state, its messages, its `update` and its
//! view. This module only collects them: one field and one message variant
//! per example, and the `match` that sends a message to its example and asks
//! an example for its screen. The few things that reach beyond one screen
//! (the dialog and the sheet, the clock, the theme) are hooks below that
//! `ShowcaseApp` calls from its `App` methods.

pub mod animation_curves;
pub mod animation_decoration;
pub mod animation_enter_exit;
pub mod animations;
pub mod async_work;
pub mod bottom_navigation;
pub mod bottom_sheet;
pub mod button;
pub mod checkbox;
pub mod checklist;
pub mod composed_inputs;
pub mod container;
pub mod date_picker;
pub mod dialog;
pub mod environment;
pub mod gestures;
pub mod grid;
pub mod image;
pub mod layout_extras;
pub mod layouts;
pub mod list;
pub mod list_gestures;
pub mod macro_basics;
pub mod macro_states;
pub mod menus;
pub mod pager;
pub mod pieces;
pub mod plugins;
pub mod progress;
pub mod radio_buttons;
pub mod radio_group;
pub mod recycled_list;
pub mod refresh;
pub mod scaffold;
pub mod scroll;
pub mod slider;
pub mod spinner;
pub mod stack;
pub mod styling;
pub mod switch;
pub mod tabs;
pub mod tabs_view;
pub mod text;
pub mod text_field;
pub mod toolbar;
pub mod transitions;

use krabik_ui_dsl::app::{Component, Environment};
use krabik_ui_dsl::command::{Command, Subscription};
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{ThemeMode, Widget};

use crate::catalog;

/// The state of every example that has some. Stateless examples (text,
/// stack, spinner, image, scroll, layouts, styling, transitions) have no
/// field.
#[derive(Default)]
pub struct Examples {
    animation_curves: animation_curves::CurvesState,
    animation_decoration: animation_decoration::DecorationState,
    animation_enter_exit: animation_enter_exit::EnterExitState,
    animations: animations::AnimationsState,
    async_work: async_work::AsyncState,
    bottom_navigation: bottom_navigation::BottomNavigationState,
    bottom_sheet: bottom_sheet::BottomSheetState,
    button: button::ButtonState,
    checkbox: checkbox::CheckboxState,
    checklist: checklist::Checklist,
    composed_inputs: composed_inputs::ComposedInputsState,
    container: container::ContainerState,
    date_picker: date_picker::DatePickerState,
    dialog: dialog::DialogState,
    environment: environment::EnvironmentState,
    gestures: gestures::GesturesState,
    grid: grid::GridState,
    layout_extras: layout_extras::LayoutExtrasState,
    list: list::ListState,
    list_gestures: list_gestures::ListGesturesState,
    macro_basics: macro_basics::MacroBasicsState,
    macro_states: macro_states::MacroStatesState,
    menus: menus::MenusState,
    pager: pager::PagerState,
    pieces: pieces::PiecesState,
    plugins: plugins::PluginsState,
    progress: progress::ProgressState,
    radio_buttons: radio_buttons::RadioButtonsState,
    radio_group: radio_group::RadioGroupState,
    recycled_list: recycled_list::RecycledListState,
    refresh: refresh::RefreshState,
    scaffold: scaffold::ScaffoldState,
    slider: slider::SliderState,
    switch: switch::SwitchState,
    tabs: tabs::TabsState,
    tabs_view: tabs_view::TabsViewState,
    text_field: text_field::TextFieldState,
    toolbar: toolbar::ToolbarState,
}

/// A message for one example, wrapped in that example's variant.
#[derive(Clone, Debug, PartialEq)]
pub enum ExampleMsg {
    AnimationCurves(animation_curves::CurvesMsg),
    AnimationDecoration(animation_decoration::DecorationMsg),
    AnimationEnterExit(animation_enter_exit::EnterExitMsg),
    Animations(animations::AnimationsMsg),
    Async(async_work::AsyncMsg),
    BottomNavigation(bottom_navigation::BottomNavigationMsg),
    BottomSheet(bottom_sheet::BottomSheetMsg),
    Button(button::ButtonMsg),
    Checkbox(checkbox::CheckboxMsg),
    Checklist(checklist::ChecklistMsg),
    ComposedInputs(composed_inputs::ComposedInputsMsg),
    Container(container::ContainerMsg),
    DatePicker(date_picker::DatePickerMsg),
    Dialog(dialog::DialogMsg),
    Environment(environment::EnvironmentMsg),
    Gestures(gestures::GesturesMsg),
    LayoutExtras(layout_extras::LayoutExtrasMsg),
    ListGestures(list_gestures::ListGesturesMsg),
    MacroBasics(macro_basics::MacroBasicsMsg),
    MacroStates(macro_states::MacroStatesMsg),
    Menus(menus::MenusMsg),
    Pager(pager::PagerMsg),
    Pieces(pieces::PiecesMsg),
    Plugins(plugins::PluginsMsg),
    Progress(progress::ProgressMsg),
    RadioButtons(radio_buttons::RadioButtonsMsg),
    RadioGroup(radio_group::RadioGroupMsg),
    RecycledList(recycled_list::RecycledListMsg),
    Refresh(refresh::RefreshMsg),
    Scaffold(scaffold::ScaffoldMsg),
    Slider(slider::SliderMsg),
    Styling(styling::StylingMsg),
    Switch(switch::SwitchMsg),
    Tabs(tabs::TabsMsg),
    TabsView(tabs_view::TabsViewMsg),
    TextField(text_field::TextFieldMsg),
    Toolbar(toolbar::ToolbarMsg),
    Transitions(transitions::TransitionsMsg),
}

impl Examples {
    /// Every example in its starting state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sends a message to its example. Commands come back wrapped the same
    /// way, so their results reach the same example.
    pub fn update(&mut self, msg: ExampleMsg) -> Command<ExampleMsg> {
        use ExampleMsg as M;
        match msg {
            M::AnimationCurves(msg) => self.animation_curves.update(msg).map(M::AnimationCurves),
            M::AnimationDecoration(msg) => self
                .animation_decoration
                .update(msg)
                .map(M::AnimationDecoration),
            M::AnimationEnterExit(msg) => self
                .animation_enter_exit
                .update(msg)
                .map(M::AnimationEnterExit),
            M::Animations(msg) => self.animations.update(msg).map(M::Animations),
            M::Async(msg) => self.async_work.update(msg).map(M::Async),
            M::BottomNavigation(msg) => self.bottom_navigation.update(msg).map(M::BottomNavigation),
            M::BottomSheet(msg) => self.bottom_sheet.update(msg).map(M::BottomSheet),
            M::Button(msg) => self.button.update(msg).map(M::Button),
            M::Checkbox(msg) => self.checkbox.update(msg).map(M::Checkbox),
            // The checklist is a full `Component`, like an app of its own.
            M::Checklist(msg) => self.checklist.update(msg).map(M::Checklist),
            M::ComposedInputs(msg) => self.composed_inputs.update(msg).map(M::ComposedInputs),
            M::Container(msg) => self.container.update(msg).map(M::Container),
            M::DatePicker(msg) => self.date_picker.update(msg).map(M::DatePicker),
            M::Dialog(msg) => self.dialog.update(msg).map(M::Dialog),
            M::Environment(msg) => self.environment.update(msg).map(M::Environment),
            M::Gestures(msg) => self.gestures.update(msg).map(M::Gestures),
            M::LayoutExtras(msg) => self.layout_extras.update(msg).map(M::LayoutExtras),
            M::ListGestures(msg) => self.list_gestures.update(msg).map(M::ListGestures),
            M::MacroBasics(msg) => self.macro_basics.update(msg).map(M::MacroBasics),
            M::MacroStates(msg) => self.macro_states.update(msg).map(M::MacroStates),
            M::Menus(msg) => self.menus.update(msg).map(M::Menus),
            M::Pager(msg) => self.pager.update(msg).map(M::Pager),
            M::Pieces(msg) => self.pieces.update(msg).map(M::Pieces),
            M::Plugins(msg) => self.plugins.update(msg).map(M::Plugins),
            M::Progress(msg) => self.progress.update(msg).map(M::Progress),
            M::RadioButtons(msg) => self.radio_buttons.update(msg).map(M::RadioButtons),
            M::RadioGroup(msg) => self.radio_group.update(msg).map(M::RadioGroup),
            M::RecycledList(msg) => self.recycled_list.update(msg).map(M::RecycledList),
            M::Refresh(msg) => self.refresh.update(msg).map(M::Refresh),
            M::Scaffold(msg) => self.scaffold.update(msg).map(M::Scaffold),
            M::Slider(msg) => self.slider.update(msg).map(M::Slider),
            M::Switch(msg) => self.switch.update(msg).map(M::Switch),
            M::Tabs(msg) => self.tabs.update(msg).map(M::Tabs),
            M::TabsView(msg) => self.tabs_view.update(msg).map(M::TabsView),
            M::TextField(msg) => self.text_field.update(msg).map(M::TextField),
            M::Toolbar(msg) => self.toolbar.update(msg).map(M::Toolbar),
            // Nothing handles these: styling's button is disabled, and
            // `ShowcaseApp::update` turns a transition into a push first.
            M::Styling(_) | M::Transitions(_) => Command::none(),
        }
    }

    /// The content of one screen, by its key, or `None` for a key no
    /// example owns.
    pub fn view(&self, key: &str) -> Option<Widget<ExampleMsg>> {
        use ExampleMsg as M;
        Some(match key {
            "animation-curves" => {
                animation_curves::view(&self.animation_curves).map(M::AnimationCurves)
            }
            "animation-decoration" => {
                animation_decoration::view(&self.animation_decoration).map(M::AnimationDecoration)
            }
            "animation-enter-exit" => {
                animation_enter_exit::view(&self.animation_enter_exit).map(M::AnimationEnterExit)
            }
            "animations" => animations::view(&self.animations).map(M::Animations),
            "async" => async_work::view(&self.async_work).map(M::Async),
            "bottom-navigation" => {
                bottom_navigation::view(&self.bottom_navigation).map(M::BottomNavigation)
            }
            "bottom-sheet" => bottom_sheet::view(&self.bottom_sheet).map(M::BottomSheet),
            "button" => button::view(&self.button).map(M::Button),
            "checkbox" => checkbox::view(&self.checkbox).map(M::Checkbox),
            "checklist" => self.checklist.view().map(M::Checklist),
            "composed-inputs" => {
                composed_inputs::view(&self.composed_inputs).map(M::ComposedInputs)
            }
            "container" => container::view(&self.container).map(M::Container),
            "date-picker" => date_picker::view(&self.date_picker).map(M::DatePicker),
            "environment" => environment::view(&self.environment).map(M::Environment),
            "gestures" => gestures::view(&self.gestures).map(M::Gestures),
            "grid" => grid::view(&self.grid),
            "image" => image::view(),
            "layout-extras" => layout_extras::view(&self.layout_extras).map(M::LayoutExtras),
            "layouts" => layouts::view(),
            "list" => list::view(&self.list),
            "list-gestures" => list_gestures::view(&self.list_gestures).map(M::ListGestures),
            "macro-basics" => macro_basics::view(&self.macro_basics).map(M::MacroBasics),
            "macro-states" => macro_states::view(&self.macro_states).map(M::MacroStates),
            "menus" => menus::view(&self.menus).map(M::Menus),
            "pager" => pager::view(&self.pager).map(M::Pager),
            "pieces" => pieces::view(&self.pieces).map(M::Pieces),
            "plugins" => plugins::view(&self.plugins).map(M::Plugins),
            "progress" => progress::view(&self.progress).map(M::Progress),
            "radio-buttons" => radio_buttons::view(&self.radio_buttons).map(M::RadioButtons),
            "radio-group" => radio_group::view(&self.radio_group).map(M::RadioGroup),
            "recycled-list" => recycled_list::view(&self.recycled_list).map(M::RecycledList),
            "refresh" => refresh::view(&self.refresh).map(M::Refresh),
            "scaffold" => scaffold::view(&self.scaffold).map(M::Scaffold),
            "scroll" => scroll::view(),
            "slider" => slider::view(&self.slider).map(M::Slider),
            "spinner" => spinner::view(),
            "stack" => stack::view(),
            "styling" => styling::view().map(M::Styling),
            "switch" => switch::view(&self.switch).map(M::Switch),
            "tabs" => tabs::view(&self.tabs).map(M::Tabs),
            "tabs-view" => tabs_view::view(&self.tabs_view).map(M::TabsView),
            "text" => text::view(),
            "text-field" => text_field::view(&self.text_field).map(M::TextField),
            "toolbar" => toolbar::view(&self.toolbar).map(M::Toolbar),
            "transitions" => transitions::view().map(M::Transitions),
            "transition-slide" | "transition-fade" | "transition-none" => transitions::demo(key),
            _ => return None,
        })
    }

    /// A whole screen: the content in a scaffold whose app bar carries the
    /// screen's title. The toolbar, bottom navigation and scaffold examples
    /// add their own chrome; it is built in their own message type, with
    /// their content, and mapped like any other view.
    pub fn screen(&self, key: &str) -> Option<Widget<ExampleMsg>> {
        use ExampleMsg as M;
        let title = catalog::title(key);
        Some(match key {
            "toolbar" => Widget::from(
                Scaffold::new()
                    .app_bar(toolbar::app_bar(title))
                    .body(toolbar::view(&self.toolbar)),
            )
            .map(M::Toolbar),
            "bottom-navigation" => Widget::from(
                Scaffold::new()
                    .app_bar(AppBar::new(title))
                    .body(bottom_navigation::view(&self.bottom_navigation))
                    .bottom_navigation(bottom_navigation::bar(&self.bottom_navigation)),
            )
            .map(M::BottomNavigation),
            "scaffold" => Widget::from(scaffold::chrome(
                &self.scaffold,
                Scaffold::new()
                    .app_bar(AppBar::new(title))
                    .body(scaffold::view(&self.scaffold)),
            ))
            .map(M::Scaffold),
            _ => Scaffold::new()
                .app_bar(AppBar::new(title))
                .body(self.view(key)?)
                .into(),
        })
    }

    /// The alert to show, if one is open: the choices of the bottom sheet
    /// example first, then the dialog example's.
    pub fn dialog<M>(&self, wrap: fn(ExampleMsg) -> M) -> Option<Dialog<M>>
    where
        M: Clone + Send + Sync + 'static,
    {
        if self.bottom_sheet.choices_open() {
            return Some(bottom_sheet::choices(move |msg| {
                wrap(ExampleMsg::BottomSheet(msg))
            }));
        }
        self.dialog
            .is_open()
            .then(|| dialog::dialog(move |msg| wrap(ExampleMsg::Dialog(msg))))
    }

    /// The bottom sheet to show, if it is open.
    pub fn sheet<M>(&self, wrap: fn(ExampleMsg) -> M) -> Option<BottomSheet<M>>
    where
        M: Clone + Send + Sync + 'static,
    {
        self.bottom_sheet.sheet_open().then(|| {
            bottom_sheet::sheet(&self.bottom_sheet, move |msg| {
                wrap(ExampleMsg::BottomSheet(msg))
            })
        })
    }

    /// Whether an alert or a sheet is on top of the screen.
    pub fn overlay_open(&self) -> bool {
        self.bottom_sheet.choices_open() || self.dialog.is_open() || self.bottom_sheet.sheet_open()
    }

    /// The message that closes the top overlay: the choices, then the
    /// dialog, then the sheet.
    pub fn close_overlay(&self) -> Option<ExampleMsg> {
        if self.bottom_sheet.choices_open() {
            Some(ExampleMsg::BottomSheet(
                bottom_sheet::BottomSheetMsg::CloseChoices,
            ))
        } else if self.dialog.is_open() {
            Some(ExampleMsg::Dialog(dialog::DialogMsg::Close))
        } else if self.bottom_sheet.sheet_open() {
            Some(ExampleMsg::BottomSheet(
                bottom_sheet::BottomSheetMsg::CloseSheet,
            ))
        } else {
            None
        }
    }

    /// The timers examples ask for: the Async example's clock.
    pub fn subscriptions(&self) -> Vec<Subscription<ExampleMsg>> {
        self.async_work
            .subscriptions()
            .into_iter()
            .map(|subscription| subscription.map(ExampleMsg::Async))
            .collect()
    }

    /// The appearance chosen on the Environment example.
    pub fn theme_mode(&self) -> ThemeMode {
        self.environment.appearance()
    }

    /// The device's language or appearance changed; the Environment example
    /// shows it.
    pub fn environment_changed(environment: &Environment) -> ExampleMsg {
        ExampleMsg::Environment(environment::EnvironmentMsg::Changed(environment.clone()))
    }
}
