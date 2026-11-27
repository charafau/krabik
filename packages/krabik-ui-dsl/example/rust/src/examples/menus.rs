//! Menus & choices: the platform's popup menu on a button or any container,
//! a dropdown, a range slider and a segmented control.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Container, Dropdown, Icon, IconButton, Menu, MenuButton, RangeSlider, Row,
    SegmentedControl, Text, Widget,
};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, page};

const COUNTRIES: [&str; 4] = ["Poland", "Japan", "Norway", "Portugal"];
const RANGES: [&str; 3] = ["Day", "Week", "Month"];

// State

#[derive(Debug)]
pub struct MenusState {
    sort: &'static str,
    action: &'static str,
    country: Option<usize>,
    price: (f32, f32),
    range: usize,
}

impl Default for MenusState {
    fn default() -> Self {
        Self {
            sort: "Name",
            action: "none",
            country: None,
            price: (20.0, 80.0),
            range: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenusMsg {
    Sort(&'static str),
    Action(&'static str),
    Country(usize),
    Price((f32, f32)),
    Range(usize),
}

impl MenusState {
    pub fn update(&mut self, msg: MenusMsg) -> Command<MenusMsg> {
        match msg {
            MenusMsg::Sort(by) => self.sort = by,
            MenusMsg::Action(action) => self.action = action,
            MenusMsg::Country(index) => self.country = Some(index),
            MenusMsg::Price(price) => self.price = price,
            MenusMsg::Range(index) => self.range = index,
        }
        Command::none()
    }
}

// View

pub fn view(state: &MenusState) -> Widget<MenusMsg> {
    page(
        "Menus & choices",
        "The platform's popup menu on a button or any container, a dropdown and a segmented control.",
        body(state),
    )
}

fn body(state: &MenusState) -> Vec<Widget<MenusMsg>> {
    let actions = || {
        Menu::new()
            .item("Rename", MenusMsg::Action("Rename"))
            .item_with_icon("Find", Icon::search(), MenusMsg::Action("Find"))
            .destructive("Delete", MenusMsg::Action("Delete"))
    };
    vec![
        Row::new()
            .spacing(12)
            .align_items(Align::Center)
            .child(
                MenuButton::new(
                    format!("Sort: {}", state.sort),
                    Menu::new()
                        .item("Name", MenusMsg::Sort("Name"))
                        .item("Date", MenusMsg::Sort("Date"))
                        .item("Size", MenusMsg::Sort("Size")),
                )
                .background(COLOR_SURFACE)
                .accessibility_label("Sort menu"),
            )
            .child(MenuButton::icon(Icon::more(), "More actions", actions()))
            .child(
                IconButton::new(Icon::search(), "Find notes")
                    .on_tap(MenusMsg::Action("Find"))
                    .tooltip("Search every note"),
            )
            .into(),
        Text::new(format!("Sorted by {}", state.sort))
            .color(COLOR_ACCENT)
            .into(),
        Container::new()
            .padding(16)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .on_tap(MenusMsg::Action("Opened"))
            .context_menu(actions())
            .accessibility_label("Context target")
            .child(Text::new("Tap to open, hold for a menu"))
            .into(),
        Text::new(format!("Last action: {}", state.action))
            .color(COLOR_ACCENT)
            .into(),
        Dropdown::new(COUNTRIES)
            .selected(state.country)
            .placeholder("Country")
            .on_select(MenusMsg::Country)
            .width(220)
            .accessibility_label("Country dropdown")
            .into(),
        Text::new(format!(
            "Country: {}",
            state.country.map_or("none", |index| COUNTRIES[index])
        ))
        .color(COLOR_ACCENT)
        .into(),
        RangeSlider::new(state.price.0, state.price.1)
            .max(100)
            .step(10.0)
            .on_change(MenusMsg::Price)
            .accessibility_label("Price range")
            .width_percent(1.0)
            .into(),
        Text::new(format!(
            "Price: {:.0} to {:.0}",
            state.price.0, state.price.1
        ))
        .color(COLOR_ACCENT)
        .into(),
        Text::new("Hold this text to copy it")
            .selectable()
            .accessibility_label("Copyable text")
            .into(),
        SegmentedControl::new(RANGES)
            .selected(state.range)
            .on_select(MenusMsg::Range)
            .width_percent(1.0)
            .into(),
        Text::new(format!("Range: {}", RANGES[state.range]))
            .color(COLOR_ACCENT)
            .into(),
    ]
}
