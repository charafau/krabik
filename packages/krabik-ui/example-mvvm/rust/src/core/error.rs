//! The failure track the UI sees.
//!
//! Every layer has its own error type: the REST client's [`HttpError`]
//! describes HTTP, and [`AppError`] describes what the user can be told.
//! `From` connects them, so `?` and `map_err(AppError::from)` move a failure
//! from one layer's track to the next. The errors stay typed all the way up:
//! a view model matches on `AppError::Offline` to offer "Retry", and a test
//! compares variants, not strings. That is why the app uses `thiserror`
//! (derives `Display`, `Error` and `From`) and not `anyhow`, which would erase
//! the type.
//!
//! [`HttpError`]: crate::data::rest_client::HttpError

use thiserror::Error;

use crate::data::rest_client::HttpError;

/// One field of a form that failed its check, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    /// The field's name, as the form labels it.
    pub field: &'static str,
    pub message: String,
}

/// Everything that can go wrong, in terms the user can act on.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum AppError {
    #[error("You are offline. Check the connection and try again.")]
    Offline,
    #[error("The server took too long to answer.")]
    Timeout,
    #[error("This was not found.")]
    NotFound,
    #[error("You are not allowed to do this.")]
    Unauthorized,
    #[error("The server failed (HTTP {0}).")]
    Server(u16),
    #[error("Some fields need fixing.")]
    Invalid(Vec<FieldError>),
    #[error("Something went wrong: {0}")]
    Unexpected(String),
}

impl AppError {
    /// Whether trying the same thing again may work: the network or the
    /// server may come back, a missing page or a bad form will not.
    pub fn can_retry(&self) -> bool {
        matches!(self, Self::Offline | Self::Timeout | Self::Server(_))
    }
}

/// How an HTTP failure looks from the app: the transport becomes "offline"
/// or "timeout", a status becomes what it means.
impl From<HttpError> for AppError {
    fn from(error: HttpError) -> Self {
        match error {
            HttpError::Connect(_) => Self::Offline,
            HttpError::Timeout => Self::Timeout,
            HttpError::Status { status: 404, .. } => Self::NotFound,
            HttpError::Status {
                status: 401 | 403, ..
            } => Self::Unauthorized,
            HttpError::Status { status, .. } => Self::Server(status),
            HttpError::Decode(detail) | HttpError::Request(detail) => Self::Unexpected(detail),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(status: u16) -> HttpError {
        HttpError::Status {
            status,
            body: String::new(),
        }
    }

    #[test]
    fn http_failures_become_what_the_user_can_act_on() {
        assert_eq!(
            AppError::from(HttpError::Connect("refused".into())),
            AppError::Offline
        );
        assert_eq!(AppError::from(status(404)), AppError::NotFound);
        assert_eq!(AppError::from(status(403)), AppError::Unauthorized);
        assert_eq!(AppError::from(status(503)), AppError::Server(503));
        assert!(AppError::from(status(503)).can_retry());
        assert!(!AppError::from(status(404)).can_retry());
    }
}
