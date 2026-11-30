//! Railway-oriented programming with krabik-ui-dsl: a sign-up form whose
//! steps are a railway of `Result`s (see `signup.rs` and `rail.rs`), and a
//! UI that shows whichever track the result ended on.
//!
//! How the railway meets the framework:
//!
//! - `update` runs the quick, pure part, [`signup::validate`], at once:
//!   field errors show without waiting.
//! - The slow part, [`signup::create_account`], talks to the outside world,
//!   so it runs in a [`Command`] off the UI thread, and its `Result` comes
//!   back as one message, `Msg::Finished`.
//! - The view renders the state, whatever track it is on. Failure is not an
//!   exception that skips the UI; it is data like success.
//!
//! The "Simulate" switches make the pretend server fail in each way, so
//! every track can be seen. `krabik run` builds and starts the app.

// Public: the toolkit is meant to be read and copied into other apps.
pub mod rail;
pub mod signup;
mod theme;

use std::time::Duration;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{
    Align, Button, Color, Column, Row, ScrollView, Spacer, Switch, Text, TextField, TextRole,
    Theme, ThemeMode, Widget,
};
use krabik_ui_dsl::view;

use signup::{Created, FakeServices, Field, SignupError, SignupForm};

/// A way to make the pretend server fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NameTaken,
    Offline,
    StoreCrashes,
    MailFails,
}

/// Everything the user can do in the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Username(String),
    Email(String),
    Password(String),
    Submit,
    /// The railway after validation finished, on one track or the other.
    Finished(Result<Created, SignupError>),
    /// Start again with an empty form.
    StartOver,
    Simulate(Failure, bool),
}

/// The state of the app.
pub struct RopExample {
    form: SignupForm,
    /// The background part of the railway is running.
    submitting: bool,
    /// Where the last attempt ended; `None` before the first one.
    outcome: Option<Result<Created, SignupError>>,
    services: FakeServices,
}

impl RopExample {
    pub fn new() -> Self {
        Self {
            form: SignupForm::default(),
            submitting: false,
            outcome: None,
            services: FakeServices {
                latency: Duration::from_millis(600),
                ..FakeServices::default()
            },
        }
    }

    /// Registers the app with the framework. The hosts call this at startup.
    pub fn install() {
        set_app_factory(Self::new);
    }

    /// The error the last attempt found in `field`, if any.
    fn field_error(&self, field: Field) -> Option<&'static str> {
        match &self.outcome {
            Some(Err(SignupError::Invalid(errors))) => errors
                .iter()
                .find(|error| error.field == field)
                .map(|error| error.message),
            _ => None,
        }
    }

    /// A text field with the error of its field under it.
    fn field(
        &self,
        label: &str,
        value: &str,
        field: Field,
        message: fn(String) -> Msg,
    ) -> Widget<Msg> {
        view! {
            Column(spacing: 4) {
                TextField(
                    value,
                    placeholder: label,
                    accessibility_label: label,
                    on_change: message,
                    .fill_width,
                    secure: field == Field::Password,
                )
                if let Some(error) = self.field_error(field) {
                    Text(error, style: TextRole::BodySmall, color: Color::ERROR)
                }
            }
        }
    }

    /// The end of the railway: a welcome on the success track, a banner on
    /// the failure track. Field errors are shown at their fields instead.
    fn outcome(&self) -> Option<Widget<Msg>> {
        let outcome = self.outcome.as_ref()?;
        if matches!(outcome, Err(SignupError::Invalid(_))) {
            return None;
        }
        Some(view! {
            match outcome {
                Ok(created) => Column(
                    padding: 16,
                    spacing: 8,
                    corner_radius: 12,
                    background: Color::SURFACE_CONTAINER,
                ) {
                    Text(
                        format!("Welcome, {}!", created.account.username.as_str()),
                        style: TextRole::TitleMedium,
                        color: Color::PRIMARY,
                    )
                    Text(format!(
                        "Account #{} for {}",
                        created.account.id,
                        created.account.email.as_str()
                    ))
                    for warning in &created.warnings {
                        Text(warning.clone(), style: TextRole::BodySmall, color: Color::ON_SURFACE_VARIANT)
                    }
                    Button::outlined("Start over", on_click: Msg::StartOver)
                },
                Err(error) => Column(
                    padding: 16,
                    spacing: 8,
                    corner_radius: 12,
                    background: Color::SURFACE_CONTAINER,
                ) {
                    Text(error.to_string(), style: TextRole::TitleMedium, color: Color::ERROR)
                    // Only a network error is worth repeating as it is.
                    if matches!(error, SignupError::Network(_)) {
                        Button::outlined("Retry", on_click: Msg::Submit)
                    }
                },
            }
        })
    }

    fn simulate(&self) -> Widget<Msg> {
        let services = &self.services;
        let switches = [
            ("Name is taken", Failure::NameTaken, services.name_taken),
            ("Server offline", Failure::Offline, services.offline),
            (
                "Store crashes",
                Failure::StoreCrashes,
                services.store_crashes,
            ),
            ("Mail fails", Failure::MailFails, services.mail_fails),
        ];
        view! {
            Column(spacing: 4) {
                Text("Simulate", style: TextRole::TitleSmall)
                Text(
                    "Make the pretend server fail, to see each track of the railway.",
                    style: TextRole::BodySmall,
                    color: Color::ON_SURFACE_VARIANT,
                )
                for (label, failure, on) in switches {
                    Row(align_items: Align::Center) {
                        Text(label)
                        Spacer
                        Switch(
                            on,
                            on_toggle: move |on| Msg::Simulate(failure, on),
                            accessibility_label: label,
                        )
                    }
                }
            }
        }
    }
}

impl Default for RopExample {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for RopExample {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Username(text) => self.form.username = text,
            Msg::Email(text) => self.form.email = text,
            Msg::Password(text) => self.form.password = text,
            Msg::Submit => {
                // The pure part of the railway, at once.
                match signup::validate(&self.form) {
                    Err(error) => self.outcome = Some(Err(error)),
                    Ok(valid) => {
                        // The rest talks to the server: off the UI thread,
                        // back as one message with the whole result.
                        self.submitting = true;
                        self.outcome = None;
                        let services = self.services;
                        return Command::perform(move || {
                            Msg::Finished(signup::create_account(valid, &services))
                        });
                    }
                }
            }
            Msg::Finished(outcome) => {
                self.submitting = false;
                self.outcome = Some(outcome);
            }
            Msg::StartOver => {
                self.form = SignupForm::default();
                self.outcome = None;
            }
            Msg::Simulate(failure, on) => match failure {
                Failure::NameTaken => self.services.name_taken = on,
                Failure::Offline => self.services.offline = on,
                Failure::StoreCrashes => self.services.store_crashes = on,
                Failure::MailFails => self.services.mail_fails = on,
            },
        }
        Command::none()
    }

    fn view(&self) -> Widget<Msg> {
        view! {
            Scaffold(app_bar: AppBar::new("Create an account")) {
                ScrollView {
                    Column(padding: 16, spacing: 12) {
                        self.field("User name", &self.form.username, Field::Username, Msg::Username)
                        self.field("E-mail", &self.form.email, Field::Email, Msg::Email)
                        self.field("Password", &self.form.password, Field::Password, Msg::Password)
                        if self.submitting {
                            Text("Creating the account…", color: Color::ON_SURFACE_VARIANT)
                        } else {
                            Button::filled("Create account", on_click: Msg::Submit)
                        }
                        if let Some(outcome) = self.outcome() {
                            outcome
                        }
                        self.simulate()
                    }
                }
            }
        }
    }
}

impl App for RopExample {
    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }
}

// Lets `krabik watch` hand a rebuilt library to the running app.
krabik_ui_dsl::hot_reload!(RopExample);

/// Called by the iOS host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "C" fn example_rop_install() {
    RopExample::install();
}

/// Called by the Android host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_example_example_1rop_AppBridge_install<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {
    RopExample::install();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(username: &str) -> RopExample {
        let mut app = RopExample::new();
        app.services.latency = Duration::ZERO;
        let _ = app.update(Msg::Username(username.into()));
        let _ = app.update(Msg::Email("ada@example.com".into()));
        let _ = app.update(Msg::Password("lovelace1815".into()));
        app
    }

    #[test]
    fn mistakes_show_at_their_fields_without_a_command() {
        let mut app = RopExample::new();
        let _ = app.update(Msg::Username("a".into()));
        let _ = app.update(Msg::Submit);
        assert!(!app.submitting);
        assert!(app.field_error(Field::Username).is_some());
        assert!(app.field_error(Field::Email).is_some());
        assert!(app.field_error(Field::Password).is_some());
        assert!(app.outcome().is_none());
    }

    #[test]
    fn a_valid_form_starts_the_rest_of_the_railway() {
        let mut app = filled("ada");
        let _ = app.update(Msg::Submit);
        assert!(app.submitting);
        assert!(app.outcome.is_none());

        // What the command sends back when it is done.
        let valid = signup::validate(&app.form).unwrap();
        let _ = app.update(Msg::Finished(signup::create_account(valid, &app.services)));
        assert!(!app.submitting);
        assert!(matches!(app.outcome, Some(Ok(_))));
        assert!(app.outcome().is_some());
    }

    #[test]
    fn a_failure_is_shown_like_a_success() {
        let mut app = filled("ada");
        let _ = app.update(Msg::Simulate(Failure::Offline, true));
        let valid = signup::validate(&app.form).unwrap();
        let _ = app.update(Msg::Finished(signup::create_account(valid, &app.services)));
        assert!(matches!(app.outcome, Some(Err(SignupError::Network(_)))));
        assert!(app.outcome().is_some());

        let _ = app.update(Msg::StartOver);
        assert_eq!(app.form, SignupForm::default());
    }
}
