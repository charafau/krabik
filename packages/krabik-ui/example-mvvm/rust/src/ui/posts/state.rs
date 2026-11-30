//! What the posts screen shows.

use crate::core::error::AppError;
use crate::domain::post::Posts;
use crate::ui::load::Load;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostsState {
    pub posts: Load<Posts>,
    /// A pull to refresh is running over posts already on screen.
    pub refreshing: bool,
    /// A refresh failed; the old posts stay, and this says why they are old.
    pub notice: Option<AppError>,
}
