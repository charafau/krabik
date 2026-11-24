//! The plugin bridge page: calls the echo plugin with a value of every kind
//! the bridge carries and shows whether the same value came back. The UI
//! tests of both platforms read its lines.

use std::collections::HashMap;

pub use krabik_echo::Everything;
use krabik_echo::{Echo, Inner, Mood};
use krabik_ui_dsl::command::{Command, Subscription};
use krabik_ui_dsl::plugin::PluginError;
use krabik_ui_dsl::ui::{Align, Column, Text, Widget};

use crate::{Msg, back_button};

/// What the checks found; `None` until the answer arrives.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Results {
    pub echo: Option<String>,
    pub refuse: Option<String>,
    pub count: Option<String>,
}

/// What Rust sends: a value of every kind, including the edges of each
/// number type, text outside ASCII and empty collections' neighbours.
pub fn sent() -> Everything {
    Everything {
        flag: false,
        small: -1,
        big: 0,
        ratio: 0.0,
        text: "zażółć 🦀".into(),
        bytes: vec![0, 1, 127, 128, 255],
        numbers: vec![i32::MIN, 0, i32::MAX],
        words: vec!["a".into(), String::new()],
        maybe_text: Some("here".into()),
        maybe_number: None,
        maybe_bytes: None,
        table: HashMap::from([("one".into(), 1), ("max".into(), i64::MAX)]),
        mood: Mood::Calm,
        moods: vec![Some(Mood::Busy), None, Some(Mood::Away)],
        inner: Inner {
            label: "inside".into(),
        },
        inners: vec![
            Inner {
                label: "first".into(),
            },
            Inner {
                label: "second".into(),
            },
        ],
        maybe_inner: Some(Inner {
            label: "maybe".into(),
        }),
    }
}

/// What should come back: `sent()` with the fields the call's own
/// arguments replace, which cross unboxed.
pub fn expected() -> Everything {
    Everything {
        flag: true,
        small: 7,
        big: 1 << 40,
        ratio: 0.25,
        mood: Mood::Away,
        maybe_number: Some(9),
        ..sent()
    }
}

/// The calls the page makes when it opens.
pub fn calls() -> Command<Msg> {
    Command::batch([
        Echo::echo(
            sent(),
            true,
            7,
            1 << 40,
            0.25,
            Mood::Away,
            Some(9),
            |answer| Msg::Echoed(Box::new(answer)),
        ),
        Echo::refuse("not today".into(), Msg::EchoRefused),
    ])
}

/// The stream the page listens to while it is open.
pub fn stream() -> Subscription<Msg> {
    Echo::count("count", 3, Msg::Counted)
}

pub fn check(answer: Result<Everything, PluginError>) -> String {
    match answer {
        Ok(value) if value == expected() => "Echo: same".into(),
        Ok(value) => format!("Echo: different: {value:?}"),
        Err(error) => format!("Echo: failed: {error}"),
    }
}

pub fn refusal(answer: Result<(), PluginError>) -> String {
    match answer {
        Err(PluginError::Native { code, message }) => format!("Refuse: {code} ({message})"),
        other => format!("Refuse: unexpected {other:?}"),
    }
}

pub fn counted(number: Result<i32, PluginError>) -> String {
    match number {
        Ok(number) => format!("Count: {number}"),
        Err(error) => format!("Count: failed: {error}"),
    }
}

pub fn view(results: &Results) -> Widget<Msg> {
    let line = |result: &Option<String>, waiting: &str| {
        Text::new(result.clone().unwrap_or_else(|| waiting.to_owned())).size(15)
    };
    Column::new()
        .padding(24)
        .spacing(12)
        .width_percent(1.0)
        .align_items(Align::Start)
        .child(back_button())
        .child(Text::new("Plugin bridge").size(24).bold())
        .child(line(&results.echo, "Echo: waiting"))
        .child(line(&results.refuse, "Refuse: waiting"))
        .child(line(&results.count, "Count: waiting"))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checks_name_what_they_found() {
        assert_eq!(check(Ok(expected())), "Echo: same");
        assert!(check(Ok(sent())).starts_with("Echo: different"));
        assert_eq!(
            refusal(Err(PluginError::Native {
                code: "refused".into(),
                message: "not today".into()
            })),
            "Refuse: refused (not today)"
        );
        assert_eq!(counted(Ok(3)), "Count: 3");
    }
}
