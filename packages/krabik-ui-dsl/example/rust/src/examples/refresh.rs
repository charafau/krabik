//! Pull to refresh: a scroll view and a recycled list, each with the
//! platform's own pull-to-refresh. The indicator stays for as long as the
//! state says the refresh is going on.

use std::time::Duration;

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Align, Column, List, Row, ScrollView, Spacer, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, COLOR_TEXT, caption};

/// How long the pretend refresh takes.
const REFRESH_TIME: Duration = Duration::from_millis(1200);

// State

/// Which container is being refreshed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Scroll,
    List,
}

/// The container being refreshed, and how often each has been. The list
/// starts at one page of rows.
#[derive(Debug)]
pub struct RefreshState {
    refreshing: Option<Target>,
    scroll_count: usize,
    list_count: usize,
}

impl Default for RefreshState {
    fn default() -> Self {
        Self {
            refreshing: None,
            scroll_count: 0,
            list_count: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RefreshMsg {
    /// The user pulled a container down.
    Pull(Target),
    /// The refresh that pull started has finished.
    Done(Target),
}

impl RefreshState {
    pub fn update(&mut self, msg: RefreshMsg) -> Command<RefreshMsg> {
        match msg {
            // The indicator shows while `refreshing` names the container;
            // the work itself is a command, like any other.
            RefreshMsg::Pull(target) => {
                if self.refreshing.is_some() {
                    return Command::none();
                }
                self.refreshing = Some(target);
                return Command::perform(move || {
                    std::thread::sleep(REFRESH_TIME);
                    RefreshMsg::Done(target)
                });
            }
            RefreshMsg::Done(target) => {
                self.refreshing = None;
                match target {
                    Target::Scroll => self.scroll_count += 1,
                    Target::List => self.list_count += 1,
                }
            }
        }
        Command::none()
    }
}

// View

/// A scroll view and a recycled list, each with the platform's own
/// pull-to-refresh. The indicator stays for as long as the app says the
/// refresh is going on.
pub fn view(state: &RefreshState) -> Widget<RefreshMsg> {
    let rows: Vec<String> = (1..=state.list_count * 5)
        .map(|index| format!("Message {index}"))
        .collect();
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .height_percent(1.0)
        .align_items(Align::Start)
        .child(
            Text::new("Pull to refresh")
                .size(28)
                .bold()
                .color(COLOR_TEXT),
        )
        .child(
            Text::new(format!("Scroll refreshes: {}", state.scroll_count))
                .size(16)
                .color(COLOR_ACCENT),
        )
        .child(
            ScrollView::new()
                .width_percent(1.0)
                .height(150)
                .background(COLOR_SURFACE)
                .corner_radius(12)
                .on_refresh(RefreshMsg::Pull(Target::Scroll))
                .refreshing(state.refreshing == Some(Target::Scroll))
                .child(
                    Column::new()
                        .padding(16)
                        .spacing(8)
                        .child(Text::new("Pull this box down").size(16).color(COLOR_TEXT))
                        .child(caption("A scroll view with on_refresh."))
                        .child(caption("The spinner is the platform's own."))
                        .child(Spacer::new().height(120))
                        .child(caption("The end.")),
                ),
        )
        .child(
            Text::new(format!("List refreshes: {}", state.list_count - 1))
                .size(16)
                .color(COLOR_ACCENT),
        )
        .child(
            List::new(rows)
                .item_height(48)
                .recycled()
                .on_refresh(RefreshMsg::Pull(Target::List))
                .refreshing(state.refreshing == Some(Target::List))
                .key(|row| row.clone())
                .row(|row| {
                    Row::new()
                        .width_percent(1.0)
                        .height(48)
                        .align_items(Align::Center)
                        .child(Text::new(row.clone()).size(16).color(COLOR_TEXT))
                        .into()
                }),
        )
        .into()
}
