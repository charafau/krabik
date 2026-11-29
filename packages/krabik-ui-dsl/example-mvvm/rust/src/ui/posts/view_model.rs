//! The posts screen's logic: load, refresh, and keep what is on screen when
//! a refresh fails.

use std::sync::Arc;

use krabik_ui_dsl::command::Command;
use tokio::runtime::Handle;

use crate::core::error::AppError;
use crate::core::task;
use crate::data::repository::posts::PostsRepository;
use crate::domain::post::{Post, Posts};
use crate::ui::load::Load;
use crate::ui::posts::state::PostsState;

/// Everything that can happen on the posts screen.
#[derive(Clone, Debug, PartialEq)]
pub enum PostsMsg {
    /// Load the posts, replacing whatever is shown (first load, "Retry").
    Load,
    /// Pull to refresh: load again, keeping the posts on screen meanwhile.
    Refresh,
    /// The repository answered.
    Loaded(Result<Posts, AppError>),
    /// A post was created on the new post screen; show it first.
    Created(Post),
    /// Navigation: the app opens the post. The view model ignores it.
    Open(u32),
    /// Navigation: the app opens the new post screen.
    Compose,
}

/// The state, and the dependencies `update` needs, injected by the app.
pub struct PostsViewModel {
    state: PostsState,
    repository: Arc<dyn PostsRepository>,
    runtime: Handle,
}

impl PostsViewModel {
    pub fn new(repository: Arc<dyn PostsRepository>, runtime: Handle) -> Self {
        Self {
            state: PostsState::default(),
            repository,
            runtime,
        }
    }

    pub fn state(&self) -> &PostsState {
        &self.state
    }

    pub fn update(&mut self, msg: PostsMsg) -> Command<PostsMsg> {
        match msg {
            PostsMsg::Load => {
                self.state.posts = Load::Loading;
                self.state.notice = None;
                return self.fetch();
            }
            PostsMsg::Refresh => {
                if self.state.refreshing || self.state.posts.is_loading() {
                    return Command::none();
                }
                self.state.refreshing = true;
                return self.fetch();
            }
            PostsMsg::Loaded(result) => {
                self.state.refreshing = false;
                match (result, &self.state.posts) {
                    // A failed refresh keeps the posts that are on screen.
                    (Err(error), Load::Ready(_)) => self.state.notice = Some(error),
                    (result, _) => {
                        self.state.notice = None;
                        self.state.posts = result.into();
                    }
                }
            }
            PostsMsg::Created(post) => {
                if let Load::Ready(posts) = &mut self.state.posts {
                    posts.items.insert(0, post);
                }
            }
            PostsMsg::Open(_) | PostsMsg::Compose => {}
        }
        Command::none()
    }

    fn fetch(&self) -> Command<PostsMsg> {
        task::run(&self.runtime, self.repository.posts(), PostsMsg::Loaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::task::test_runtime;
    use crate::data::repository::posts::FakeRepository;

    fn view_model() -> PostsViewModel {
        PostsViewModel::new(
            Arc::new(FakeRepository::with_posts(&["One"])),
            test_runtime(),
        )
    }

    fn posts(titles: &[&str]) -> Posts {
        Posts {
            items: titles
                .iter()
                .zip(1..)
                .map(|(title, id)| Post {
                    id,
                    author_id: 1,
                    title: (*title).into(),
                    body: String::new(),
                })
                .collect(),
            from_cache: false,
        }
    }

    #[test]
    fn loading_starts_a_request_and_its_answer_is_shown() {
        let mut view_model = view_model();
        let command = view_model.update(PostsMsg::Load);
        assert!(!command.is_none());
        assert!(view_model.state().posts.is_loading());

        view_model.update(PostsMsg::Loaded(Ok(posts(&["One"]))));
        assert_eq!(view_model.state().posts, Load::Ready(posts(&["One"])));
    }

    #[test]
    fn a_failed_first_load_is_shown_as_the_error() {
        let mut view_model = view_model();
        view_model.update(PostsMsg::Load);
        view_model.update(PostsMsg::Loaded(Err(AppError::Offline)));
        assert_eq!(view_model.state().posts, Load::Failed(AppError::Offline));
    }

    #[test]
    fn a_failed_refresh_keeps_the_posts_on_screen() {
        let mut view_model = view_model();
        view_model.update(PostsMsg::Loaded(Ok(posts(&["One"]))));
        assert!(!view_model.update(PostsMsg::Refresh).is_none());
        assert!(view_model.state().refreshing);
        // A second pull while one runs starts nothing.
        assert!(view_model.update(PostsMsg::Refresh).is_none());

        view_model.update(PostsMsg::Loaded(Err(AppError::Timeout)));
        assert!(!view_model.state().refreshing);
        assert_eq!(view_model.state().posts, Load::Ready(posts(&["One"])));
        assert_eq!(view_model.state().notice, Some(AppError::Timeout));
    }

    #[test]
    fn a_created_post_goes_first() {
        let mut view_model = view_model();
        view_model.update(PostsMsg::Loaded(Ok(posts(&["One"]))));
        let created = posts(&["New"]).items.remove(0);
        view_model.update(PostsMsg::Created(created));
        let shown = view_model.state().posts.ready().unwrap();
        assert_eq!(shown.items[0].title, "New");
        assert_eq!(shown.items.len(), 2);
    }
}
