//! Everything an application usually needs, in one import:
//!
//! ```rust,ignore
//! use krabik_ui_dsl::prelude::*;
//! ```
//!
//! `view!` names widgets without a path (`Column(spacing: 8) { … }`), so a
//! view file would otherwise import every widget it uses one by one. The
//! prelude brings in the widgets and style values from [`crate::ui`], the
//! component traits from [`crate::app`], commands, navigation, the scaffold,
//! dialogs and sheets, and the `view!` and `#[plugin]` macros.
//!
//! The names do not clash with each other. An item an application defines
//! itself takes precedence over a glob import, so an app type named `Route`
//! or `Card` still works. The engine internals stay out: reach them by their
//! full path.

pub use crate::app::{App, Component, Environment, set_app_factory};
pub use crate::command::{Command, Dispatcher, Subscription};
pub use crate::navigation::*;
pub use crate::presentation::*;
pub use crate::scaffold::*;
pub use crate::ui::*;
pub use crate::{plugin, view};

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Increment,
    }

    /// A view written with nothing but the prelude in scope compiles: every
    /// name `view!` and the builders need is there.
    #[test]
    fn view_needs_only_the_prelude() {
        let count = 3;
        let screen: Widget<Msg> = view! {
            Scaffold(app_bar: AppBar::new("Counter")) {
                Column(padding: 24, spacing: 12) {
                    Text(
                        format!("Count: {count}"),
                        style: TextRole::HeadlineMedium,
                        color: Color::PRIMARY,
                    )
                    Button::filled("+1", on_click: Msg::Increment)
                }
            }
        };
        let _: Command<Msg> = Command::none();

        assert!(!screen.children().is_empty());
    }
}
