//! What the post detail screen shows.

use crate::domain::post::PostDetail;
use crate::ui::load::Load;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostDetailState {
    /// The post this screen is for.
    pub id: u32,
    pub detail: Load<PostDetail>,
}
