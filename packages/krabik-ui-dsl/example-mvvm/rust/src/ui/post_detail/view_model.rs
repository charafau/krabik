//! The post detail screen's logic: load one post with its comments.

use std::sync::Arc;

use krabik_ui_dsl::command::Command;
use tokio::runtime::Handle;

use crate::core::error::AppError;
use crate::core::task;
use crate::data::repository::posts::PostsRepository;
use crate::domain::post::PostDetail;
use crate::ui::load::Load;
use crate::ui::post_detail::state::PostDetailState;

#[derive(Clone, Debug, PartialEq)]
pub enum PostDetailMsg {
    /// Load the post and its comments (on opening, and "Retry").
    Load,
    Loaded(Result<PostDetail, AppError>),
}

pub struct PostDetailViewModel {
    state: PostDetailState,
    repository: Arc<dyn PostsRepository>,
    runtime: Handle,
}

impl PostDetailViewModel {
    pub fn new(id: u32, repository: Arc<dyn PostsRepository>, runtime: Handle) -> Self {
        Self {
            state: PostDetailState {
                id,
                detail: Load::Idle,
            },
            repository,
            runtime,
        }
    }

    pub fn state(&self) -> &PostDetailState {
        &self.state
    }

    pub fn update(&mut self, msg: PostDetailMsg) -> Command<PostDetailMsg> {
        match msg {
            PostDetailMsg::Load => {
                self.state.detail = Load::Loading;
                return task::run(
                    &self.runtime,
                    self.repository.detail(self.state.id),
                    PostDetailMsg::Loaded,
                );
            }
            PostDetailMsg::Loaded(result) => self.state.detail = result.into(),
        }
        Command::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::task::test_runtime;
    use crate::data::repository::posts::FakeRepository;

    #[test]
    fn loading_shows_the_detail_or_the_error() {
        let repository = FakeRepository::with_posts(&["One"]);
        let detail = repository.detail.clone().unwrap();
        let mut view_model = PostDetailViewModel::new(1, Arc::new(repository), test_runtime());
        assert!(!view_model.update(PostDetailMsg::Load).is_none());
        assert!(view_model.state().detail.is_loading());

        view_model.update(PostDetailMsg::Loaded(Ok(detail.clone())));
        assert_eq!(view_model.state().detail, Load::Ready(detail));
        view_model.update(PostDetailMsg::Loaded(Err(AppError::NotFound)));
        assert_eq!(view_model.state().detail, Load::Failed(AppError::NotFound));
    }
}
