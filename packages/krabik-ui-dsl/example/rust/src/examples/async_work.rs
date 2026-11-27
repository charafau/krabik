//! Async: work that does not block the UI. `update` returns a command for a
//! slow request whose result arrives as a message, and a subscription ticks
//! a clock while it is switched on.

use std::time::Duration;

use krabik_ui_dsl::command::{Command, Subscription};
use krabik_ui_dsl::ui::{Align, Button, ProgressIndicator, Row, Spacer, Switch, Text, Widget};

use crate::common::{COLOR_ACCENT, COLOR_TEXT, body, page};

/// How long the pretend request takes.
const LOAD_TIME: Duration = Duration::from_millis(2500);

// State

#[derive(Debug, Default)]
pub struct AsyncState {
    /// Whether a load is running, and what the last one returned.
    loading: bool,
    loaded: Option<u32>,
    /// Taps while the load runs, to show the screen stays live.
    taps: u32,
    clock_on: bool,
    ticks: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsyncMsg {
    /// Asks for the items; they arrive later as `Loaded`.
    Load,
    /// The background work finished with this many items.
    Loaded(u32),
    Tap,
    /// The clock was switched on or off.
    Clock(bool),
    /// One second passed while the clock was on.
    Tick,
}

impl AsyncState {
    pub fn update(&mut self, msg: AsyncMsg) -> Command<AsyncMsg> {
        match msg {
            // Slow work never runs here: `update` is on the UI thread. It is
            // described as a command, runs on another thread, and its result
            // comes back as `Loaded`.
            AsyncMsg::Load => {
                if self.loading {
                    return Command::none();
                }
                self.loading = true;
                let round = self.loaded.map_or(1, |_| 2);
                return Command::perform(move || {
                    std::thread::sleep(LOAD_TIME);
                    AsyncMsg::Loaded(3 * round)
                });
            }
            AsyncMsg::Loaded(items) => {
                self.loading = false;
                self.loaded = Some(items);
            }
            AsyncMsg::Tap => self.taps += 1,
            AsyncMsg::Clock(on) => self.clock_on = on,
            AsyncMsg::Tick => self.ticks += 1,
        }
        Command::none()
    }

    /// The clock ticks only while it is switched on. The runtime starts and
    /// stops the timer by comparing this list after every message, and
    /// pauses it while the app is in the background.
    pub fn subscriptions(&self) -> Vec<Subscription<AsyncMsg>> {
        if self.clock_on {
            vec![Subscription::every("clock", Duration::from_secs(1), || {
                AsyncMsg::Tick
            })]
        } else {
            Vec::new()
        }
    }
}

// View

pub fn view(state: &AsyncState) -> Widget<AsyncMsg> {
    let status = match (state.loading, state.loaded) {
        (true, _) => "Loading…".to_string(),
        (false, Some(items)) => format!("Loaded {items} items"),
        (false, None) => "Nothing loaded yet".to_string(),
    };
    let mut status_row = Row::new()
        .spacing(12)
        .align_items(Align::Center)
        .child(Text::new(status).size(16).color(COLOR_TEXT));
    if state.loading {
        status_row = status_row.child(
            ProgressIndicator::indeterminate()
                .color(COLOR_ACCENT)
                .accessibility_label("Loading spinner")
                .width(20)
                .height(20),
        );
    }
    page(
        "Async",
        "update returns a command for slow work; the result arrives as a message.",
        body![
            Button::new("Load")
                .on_click(AsyncMsg::Load)
                .enabled(!state.loading),
            status_row,
            // The screen stays live while the request runs.
            Text::new(format!("Taps: {}", state.taps))
                .size(16)
                .color(COLOR_TEXT),
            Button::new("Tap").on_click(AsyncMsg::Tap),
            Row::new()
                .width_percent(1.0)
                .align_items(Align::Center)
                .child(Text::new("Clock").size(18).color(COLOR_TEXT))
                .child(Spacer::new())
                .child(
                    Switch::new(state.clock_on)
                        .on_toggle(AsyncMsg::Clock)
                        .accessibility_label("Clock"),
                ),
            Text::new(format!("Ticks: {}", state.ticks))
                .size(16)
                .color(COLOR_TEXT),
        ],
    )
}
