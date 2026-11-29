//! The new post screen's logic: the form is checked on the railway first,
//! and only a valid post reaches the repository.

use std::sync::Arc;

use krabik_ui_dsl::command::Command;
use tokio::runtime::Handle;

use crate::core::error::AppError;
use crate::core::task;
use crate::data::repository::posts::PostsRepository;
use crate::domain::post::{NewPost, Post};
use crate::ui::load::Load;
use crate::ui::new_post::state::NewPostState;

#[derive(Clone, Debug, PartialEq)]
pub enum NewPostMsg {
    Title(String),
    Body(String),
    Publish,
    /// The server answered. On success the app closes the screen.
    Published(Result<Post, AppError>),
}

pub struct NewPostViewModel {
    state: NewPostState,
    repository: Arc<dyn PostsRepository>,
    runtime: Handle,
}

impl NewPostViewModel {
    pub fn new(repository: Arc<dyn PostsRepository>, runtime: Handle) -> Self {
        Self {
            state: NewPostState::default(),
            repository,
            runtime,
        }
    }

    pub fn state(&self) -> &NewPostState {
        &self.state
    }

    pub fn update(&mut self, msg: NewPostMsg) -> Command<NewPostMsg> {
        match msg {
            NewPostMsg::Title(text) => self.state.title = text,
            NewPostMsg::Body(text) => self.state.body = text,
            NewPostMsg::Publish => {
                if self.state.saving.is_loading() {
                    return Command::none();
                }
                // The quick, pure part of the railway runs here at once;
                // only its success track goes on to the network.
                match NewPost::validate(&self.state.title, &self.state.body) {
                    Err(AppError::Invalid(errors)) => self.state.errors = errors,
                    Err(error) => self.state.saving = Load::Failed(error),
                    Ok(post) => {
                        self.state.errors.clear();
                        self.state.saving = Load::Loading;
                        return task::run(
                            &self.runtime,
                            self.repository.create(post),
                            NewPostMsg::Published,
                        );
                    }
                }
            }
            NewPostMsg::Published(result) => self.state.saving = result.into(),
        }
        Command::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::task::test_runtime;
    use crate::data::repository::posts::FakeRepository;

    fn view_model() -> (NewPostViewModel, Arc<FakeRepository>) {
        let repository = Arc::new(FakeRepository::with_posts(&[]));
        (
            NewPostViewModel::new(repository.clone(), test_runtime()),
            repository,
        )
    }

    #[test]
    fn an_invalid_form_shows_every_error_and_sends_nothing() {
        let (mut view_model, repository) = view_model();
        view_model.update(NewPostMsg::Title("Hi".into()));
        assert!(view_model.update(NewPostMsg::Publish).is_none());
        assert!(view_model.state().error("Title").is_some());
        assert!(view_model.state().error("Body").is_some());
        assert!(repository.created.lock().unwrap().is_empty());
    }

    #[test]
    fn a_valid_form_is_published() {
        let (mut view_model, _) = view_model();
        view_model.update(NewPostMsg::Title("Hello".into()));
        view_model.update(NewPostMsg::Body("A body long enough.".into()));
        assert!(!view_model.update(NewPostMsg::Publish).is_none());
        assert!(view_model.state().errors.is_empty());
        assert!(view_model.state().saving.is_loading());
        // A second tap while it is sent does nothing.
        assert!(view_model.update(NewPostMsg::Publish).is_none());

        view_model.update(NewPostMsg::Published(Err(AppError::Offline)));
        assert_eq!(view_model.state().saving, Load::Failed(AppError::Offline));
    }
}
