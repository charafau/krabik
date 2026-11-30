//! What the new post screen shows.

use crate::core::error::FieldError;
use crate::domain::post::Post;
use crate::ui::load::Load;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewPostState {
    /// The fields as typed.
    pub title: String,
    pub body: String,
    /// The fields that failed their check at the last "Publish".
    pub errors: Vec<FieldError>,
    /// The request: `Idle` until "Publish", then its result.
    pub saving: Load<Post>,
}

impl NewPostState {
    /// The message for one field, if it failed.
    pub fn error(&self, field: &str) -> Option<&str> {
        self.errors
            .iter()
            .find(|error| error.field == field)
            .map(|error| error.message.as_str())
    }
}
