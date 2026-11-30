//! Questions `krabik create` asks for the values left out of its command
//! line.
//!
//! The rules (what is asked, what falls back to a default, what is an error)
//! are in [`create_args`], which talks to the user only through [`Ask`]. So
//! the rules can be tested with a fake, and only [`Terminal`] touches the
//! real terminal.

use std::io::IsTerminal;

use anyhow::{Result, anyhow};
use inquire::error::InquireError;
use inquire::ui::RenderConfig;
use inquire::validator::Validation;
use inquire::{CustomUserError, Text};

use crate::naming::{ProjectName, validate_package_prefix};

/// The app name a question suggests, and the one an empty answer gives.
pub const DEFAULT_NAME: &str = "my-app";

/// The package prefix a question suggests, and the one used when nobody can
/// be asked.
pub const DEFAULT_PACKAGE: &str = "com.example";

/// A way to ask the user for one value.
pub trait Ask {
    /// Asks for a value under `label`, showing `placeholder` until the user
    /// types. An empty answer is the placeholder. `check` rejects a wrong
    /// answer, and its message is shown so the user can try again.
    fn ask(
        &mut self,
        label: &str,
        placeholder: &str,
        check: fn(&str) -> Result<()>,
    ) -> Result<String>;
}

/// Asks in the terminal, one line per question, with the placeholder dimmed.
pub struct Terminal;

impl Ask for Terminal {
    fn ask(
        &mut self,
        label: &str,
        placeholder: &str,
        check: fn(&str) -> Result<()>,
    ) -> Result<String> {
        // An empty answer stands for the placeholder, so it is always valid
        // here; anything typed must pass `check`.
        let validator = move |answer: &str| -> Result<Validation, CustomUserError> {
            if answer.trim().is_empty() {
                return Ok(Validation::Valid);
            }
            Ok(match check(answer.trim()) {
                Ok(()) => Validation::Valid,
                Err(error) => Validation::Invalid(error.to_string().into()),
            })
        };
        // inquire paints the placeholder and the errors itself; turn that
        // off where the rest of the CLI prints without colors too.
        let render = if crate::colors_enabled() {
            RenderConfig::default_colored()
        } else {
            RenderConfig::empty()
        };
        // The line left behind after Enter shows the value that is used, so
        // an empty answer reads as the placeholder rather than as nothing.
        let used = |answer: &str| {
            let answer = answer.trim();
            if answer.is_empty() {
                placeholder.to_owned()
            } else {
                answer.to_owned()
            }
        };
        let answer = Text::new(label)
            .with_placeholder(placeholder)
            .with_validator(validator)
            .with_formatter(&used)
            .with_render_config(render)
            .prompt()
            .map_err(|error| match error {
                InquireError::OperationCanceled | InquireError::OperationInterrupted => {
                    anyhow!("create cancelled")
                }
                other => anyhow!("failed to read the answer: {other}"),
            })?;
        Ok(used(&answer))
    }
}

/// Whether the user can be asked: both stdin and stdout are a terminal. In a
/// script or in CI nothing is asked, so nothing waits for an answer.
pub fn interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// The app name and package prefix for `krabik create`.
///
/// A value given on the command line is used as it is. A missing one is
/// asked for when the session is `interactive`. Otherwise a missing package
/// is `com.example` and a missing name is an error, since there is no good
/// name to guess.
pub fn create_args(
    name: Option<String>,
    package: Option<String>,
    interactive: bool,
    ask: &mut impl Ask,
) -> Result<(String, String)> {
    let name = match name {
        Some(name) => name,
        None if interactive => ask.ask("App name:", DEFAULT_NAME, check_name)?,
        None => {
            return Err(anyhow!(
                "missing app name: run `krabik create <name>`, or run it in a terminal to be asked"
            ));
        }
    };
    let package = match package {
        Some(package) => package,
        None if interactive => ask.ask("Package:", DEFAULT_PACKAGE, validate_package_prefix)?,
        None => DEFAULT_PACKAGE.to_owned(),
    };
    Ok((name, package))
}

/// Checks a typed app name with the same rules the project is created with.
fn check_name(name: &str) -> Result<()> {
    ProjectName::parse(name).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Answers questions from a list and remembers what was asked.
    struct Fake {
        /// The answers still to give, in order.
        answers: Vec<&'static str>,
        /// The labels of the questions asked so far.
        asked: Vec<String>,
    }

    impl Fake {
        /// A fake that gives `answers` in order.
        fn new(answers: &[&'static str]) -> Self {
            Self {
                answers: answers.to_vec(),
                asked: Vec::new(),
            }
        }
    }

    impl Ask for Fake {
        fn ask(
            &mut self,
            label: &str,
            placeholder: &str,
            check: fn(&str) -> Result<()>,
        ) -> Result<String> {
            self.asked.push(label.to_owned());
            let answer = self.answers.remove(0);
            let answer = if answer.is_empty() {
                placeholder
            } else {
                answer
            };
            check(answer)?;
            Ok(answer.to_owned())
        }
    }

    #[test]
    fn values_on_the_command_line_are_not_asked_for() {
        let mut fake = Fake::new(&[]);
        let args = create_args(
            Some("demo".into()),
            Some("com.acme".into()),
            true,
            &mut fake,
        )
        .unwrap();
        assert_eq!(args, ("demo".into(), "com.acme".into()));
        assert!(fake.asked.is_empty());
    }

    #[test]
    fn only_the_missing_values_are_asked_for() {
        let mut fake = Fake::new(&["shop"]);
        let args = create_args(None, Some("com.acme".into()), true, &mut fake).unwrap();
        assert_eq!(args, ("shop".into(), "com.acme".into()));
        assert_eq!(fake.asked, ["App name:"]);

        let mut fake = Fake::new(&["org.shop"]);
        let args = create_args(Some("demo".into()), None, true, &mut fake).unwrap();
        assert_eq!(args, ("demo".into(), "org.shop".into()));
        assert_eq!(fake.asked, ["Package:"]);
    }

    #[test]
    fn an_empty_answer_takes_the_placeholder() {
        let mut fake = Fake::new(&["", ""]);
        let args = create_args(None, None, true, &mut fake).unwrap();
        assert_eq!(args, (DEFAULT_NAME.into(), DEFAULT_PACKAGE.into()));
        assert_eq!(fake.asked, ["App name:", "Package:"]);
    }

    #[test]
    fn without_a_terminal_nothing_is_asked() {
        let mut fake = Fake::new(&[]);
        let error = create_args(None, None, false, &mut fake).unwrap_err();
        assert!(error.to_string().contains("missing app name"), "{error}");

        let args = create_args(Some("demo".into()), None, false, &mut fake).unwrap();
        assert_eq!(args, ("demo".into(), DEFAULT_PACKAGE.into()));
        assert!(fake.asked.is_empty());
    }

    #[test]
    fn answers_are_checked_like_command_line_values() {
        assert!(check_name("my-app").is_ok());
        assert!(check_name("My App").is_err());
        assert!(validate_package_prefix("com..bad").is_err());
    }
}
