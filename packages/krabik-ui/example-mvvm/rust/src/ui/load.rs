//! The state of something that loads: the railway's result kept as it is,
//! plus the moments before it arrives.

use crate::core::error::AppError;

/// Where a load is. A view model keeps one per thing it loads; the view
/// matches on it and draws one of the four.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Load<T> {
    /// Nothing asked yet.
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(AppError),
}

impl<T> Load<T> {
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }

    /// The loaded value, if there is one.
    pub fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }
}

/// The end of a railway lands on one of the two tracks.
impl<T> From<Result<T, AppError>> for Load<T> {
    fn from(result: Result<T, AppError>) -> Self {
        match result {
            Ok(value) => Self::Ready(value),
            Err(error) => Self::Failed(error),
        }
    }
}
