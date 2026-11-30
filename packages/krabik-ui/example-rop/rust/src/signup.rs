//! Creating an account, as a railway: every step is a function from the
//! last step's output to a `Result`, and the first failure takes the rest
//! of the way on the failure track.
//!
//! ```text
//!  form ─ validate ─ canonicalize ─ check name ─ save ─ welcome mail ─ Created
//!            │                          │          │        (tee: a failure
//!            ▼                          ▼          ▼         is a warning)
//!         Invalid                 Taken/Network  Storage ──────────────▶ SignupError
//! ```
//!
//! Nothing here knows about the UI. The app calls [`validate`] in `update`,
//! runs [`create_account`] in a background command, and shows whichever
//! track the result came out on.

use std::fmt;
use std::time::Duration;

use crate::rail::{Validation, check, tee, try_catch, validate3};

/// What the user typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignupForm {
    pub username: String,
    pub email: String,
    pub password: String,
}

/// A field of the form, so an error can be shown next to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Username,
    Email,
    Password,
}

/// What is wrong with one field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub field: Field,
    pub message: &'static str,
}

/// Everything that can put the sign-up on the failure track. One type for
/// the whole railway: each step's own error is mapped into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignupError {
    /// The form has mistakes, all of them listed.
    Invalid(Vec<FieldError>),
    /// Someone already has that name.
    UsernameTaken(String),
    /// The server could not be asked; trying again may work.
    Network(String),
    /// The account could not be stored.
    Storage(String),
}

impl fmt::Display for SignupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(errors) => write!(f, "{} fields need a fix", errors.len()),
            Self::UsernameTaken(name) => write!(f, "The name \"{name}\" is taken"),
            Self::Network(reason) => write!(f, "No connection: {reason}"),
            Self::Storage(reason) => write!(f, "The account could not be saved: {reason}"),
        }
    }
}

/// A user name: 3 to 20 letters, digits or `_`. Only [`Username::parse`]
/// makes one, so a `Username` is always valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Username(String);

impl Username {
    pub fn parse(text: &str) -> Result<Self, FieldError> {
        let error = |message| FieldError {
            field: Field::Username,
            message,
        };
        let text = text.trim();
        if !(3..=20).contains(&text.chars().count()) {
            return Err(error("Use 3 to 20 characters"));
        }
        if !text.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Err(error("Use letters, digits and _ only"));
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An e-mail address with a name, an `@` and a domain with a dot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn parse(text: &str) -> Result<Self, FieldError> {
        let text = text.trim();
        let valid = text.split_once('@').is_some_and(|(name, domain)| {
            !name.is_empty() && !domain.contains('@') && domain.contains('.')
        });
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(FieldError {
                field: Field::Email,
                message: "Enter an address like ada@example.com",
            })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A password of at least 8 characters with a digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    pub fn parse(text: &str) -> Result<Self, FieldError> {
        let error = |message| FieldError {
            field: Field::Password,
            message,
        };
        if text.chars().count() < 8 {
            return Err(error("Use at least 8 characters"));
        }
        if !text.chars().any(|c| c.is_ascii_digit()) {
            return Err(error("Add a digit"));
        }
        Ok(Self(text.to_owned()))
    }
}

/// A form that passed every check: the input of the rest of the railway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidSignup {
    pub username: Username,
    pub email: Email,
    pub password: Password,
}

/// A stored account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub username: Username,
    pub email: Email,
}

/// The success track's end: the account, and what went wrong on the way
/// without stopping it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Created {
    pub account: Account,
    pub warnings: Vec<String>,
}

/// The first switch: every field is checked, and all their errors are
/// reported together ("parallel validation"). Then the one-track
/// [`canonicalize`] is lifted onto the success track with `map`.
pub fn validate(form: &SignupForm) -> Result<ValidSignup, SignupError> {
    let checked: Validation<_, FieldError> = validate3(
        check(Username::parse(&form.username)),
        check(Email::parse(&form.email)),
        check(Password::parse(&form.password)),
    );
    checked
        .map(|(username, email, password)| ValidSignup {
            username,
            email,
            password,
        })
        .map(canonicalize)
        .map_err(SignupError::Invalid)
}

/// A one-track function: it cannot fail, so it has no `Result`. Names and
/// addresses are compared in lower case.
pub fn canonicalize(signup: ValidSignup) -> ValidSignup {
    ValidSignup {
        username: Username(signup.username.0.to_lowercase()),
        email: Email(signup.email.0.to_lowercase()),
        ..signup
    }
}

/// The outside world the railway talks to. The app uses [`FakeServices`];
/// a real app would talk to its server here.
pub trait Services {
    /// Whether the name is in use; `Err` when the server cannot be reached.
    fn username_taken(&self, username: &Username) -> Result<bool, String>;
    /// Stores the account and returns its id. It may panic, like a library
    /// that was not written with `Result`.
    fn store(&self, signup: &ValidSignup) -> u64;
    /// Sends the welcome mail.
    fn send_welcome(&self, email: &Email) -> Result<(), String>;
}

/// The rest of the railway, after the form is valid: the steps that talk to
/// the outside world. The app runs it in a background command.
///
/// Each step is a switch plugged in with `and_then` (bind); the last one is
/// a dead-end step on the success track, put in with `map`. Written with
/// `?` it is the same railway:
///
/// ```ignore
/// let signup = check_username_free(signup, services)?;
/// let account = save_account(signup, services)?;
/// Ok(send_welcome_email(account, services))
/// ```
pub fn create_account(
    signup: ValidSignup,
    services: &impl Services,
) -> Result<Created, SignupError> {
    check_username_free(signup, services)
        .and_then(|signup| save_account(signup, services))
        .map(|account| send_welcome_email(account, services))
}

/// A switch: the name is free, or the railway ends with `UsernameTaken`. A
/// network error is the service's own `String`, mapped onto the railway's
/// error type with `map_err`.
fn check_username_free(
    signup: ValidSignup,
    services: &impl Services,
) -> Result<ValidSignup, SignupError> {
    let taken = services
        .username_taken(&signup.username)
        .map_err(SignupError::Network)?;
    if taken {
        Err(SignupError::UsernameTaken(
            signup.username.as_str().to_owned(),
        ))
    } else {
        Ok(signup)
    }
}

/// A switch made from code that panics: [`try_catch`] puts a panic on the
/// failure track.
fn save_account(signup: ValidSignup, services: &impl Services) -> Result<Account, SignupError> {
    let id = try_catch(|| services.store(&signup), SignupError::Storage)?;
    Ok(Account {
        id,
        username: signup.username,
        email: signup.email,
    })
}

/// A dead-end step: the account exists whether the mail goes out or not, so
/// a failure here is a warning, not a derailment. [`tee`] logs it on the
/// way.
fn send_welcome_email(account: Account, services: &impl Services) -> Created {
    let sent = tee(services.send_welcome(&account.email), |result| {
        if let Err(reason) = result {
            eprintln!(
                "welcome mail to {} failed: {reason}",
                account.email.as_str()
            );
        }
    });
    Created {
        warnings: sent
            .err()
            .map(|reason| format!("The welcome mail was not sent: {reason}"))
            .into_iter()
            .collect(),
        account,
    }
}

/// Pretend services, with a switch for every way they can fail, so the app
/// can show each track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FakeServices {
    /// Every name is taken.
    pub name_taken: bool,
    /// The server cannot be reached.
    pub offline: bool,
    /// The store panics.
    pub store_crashes: bool,
    /// The mail cannot be sent.
    pub mail_fails: bool,
    /// How long each call takes, to see the work happen.
    pub latency: Duration,
}

impl Services for FakeServices {
    fn username_taken(&self, _username: &Username) -> Result<bool, String> {
        std::thread::sleep(self.latency);
        if self.offline {
            Err("the server did not answer".to_owned())
        } else {
            Ok(self.name_taken)
        }
    }

    fn store(&self, _signup: &ValidSignup) -> u64 {
        std::thread::sleep(self.latency);
        if self.store_crashes {
            panic!("the database connection was closed");
        }
        42
    }

    fn send_welcome(&self, _email: &Email) -> Result<(), String> {
        if self.mail_fails {
            Err("the mail server refused it".to_owned())
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(username: &str, email: &str, password: &str) -> SignupForm {
        SignupForm {
            username: username.into(),
            email: email.into(),
            password: password.into(),
        }
    }

    fn good() -> SignupForm {
        form("  Ada_L ", "Ada@Example.com", "lovelace1815")
    }

    #[test]
    fn a_good_form_is_validated_and_canonicalized() {
        let valid = validate(&good()).unwrap();
        assert_eq!(valid.username.as_str(), "ada_l");
        assert_eq!(valid.email.as_str(), "ada@example.com");
    }

    #[test]
    fn every_field_error_is_reported_at_once() {
        let Err(SignupError::Invalid(errors)) = validate(&form("a", "nope", "short")) else {
            panic!("expected the failure track");
        };
        let fields: Vec<Field> = errors.iter().map(|error| error.field).collect();
        assert_eq!(fields, [Field::Username, Field::Email, Field::Password]);
    }

    #[test]
    fn the_happy_path_ends_with_the_account() {
        let created = create_account(validate(&good()).unwrap(), &FakeServices::default());
        let created = created.unwrap();
        assert_eq!(created.account.id, 42);
        assert!(created.warnings.is_empty());
    }

    #[test]
    fn a_taken_name_derails_before_anything_is_stored() {
        let services = FakeServices {
            name_taken: true,
            store_crashes: true,
            ..FakeServices::default()
        };
        // The store would crash, but the railway never gets there.
        assert_eq!(
            create_account(validate(&good()).unwrap(), &services),
            Err(SignupError::UsernameTaken("ada_l".into()))
        );
    }

    #[test]
    fn a_network_error_is_mapped_onto_the_railway() {
        let services = FakeServices {
            offline: true,
            ..FakeServices::default()
        };
        assert!(matches!(
            create_account(validate(&good()).unwrap(), &services),
            Err(SignupError::Network(_))
        ));
    }

    #[test]
    fn a_panicking_store_is_caught() {
        let services = FakeServices {
            store_crashes: true,
            ..FakeServices::default()
        };
        assert_eq!(
            create_account(validate(&good()).unwrap(), &services),
            Err(SignupError::Storage(
                "the database connection was closed".into()
            ))
        );
    }

    #[test]
    fn a_failed_mail_is_a_warning_not_a_failure() {
        let services = FakeServices {
            mail_fails: true,
            ..FakeServices::default()
        };
        let created = create_account(validate(&good()).unwrap(), &services).unwrap();
        assert_eq!(created.warnings.len(), 1);
    }
}
