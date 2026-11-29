//! A layered krabik app: views, view models, repositories, data sources and
//! a REST client over `reqwest`, wired by constructor injection, with every
//! failure on a typed railway. It reads and writes posts on
//! <https://jsonplaceholder.typicode.com>.
//!
//! The layers, each only talking to the one below:
//!
//! ```text
//! ui/<screen>/view.rs        state -> widgets, sends messages
//! ui/<screen>/view_model.rs  state + update; starts repository tasks
//! data/repository            app models, cache, AppError
//! data/remote, data/local    one source each: the API's DTOs, the cache
//! data/rest_client.rs        reqwest, JSON, HttpError
//! ```
//!
//! `di.rs` builds the real objects once; this file holds the view models,
//! routes messages to them, and keeps the navigation stack. See the
//! README for a request traced through every layer.

pub mod core;
pub mod data;
pub mod di;
pub mod domain;
mod theme;
pub mod ui;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::navigation::{Navigation, Route};
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{Theme, ThemeMode, Widget};

use di::AppDependencies;
use ui::new_post::view_model::{NewPostMsg, NewPostViewModel};
use ui::post_detail::view_model::{PostDetailMsg, PostDetailViewModel};
use ui::posts::view_model::{PostsMsg, PostsViewModel};

/// Everything that can happen in the app: one variant per screen, and back.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Posts(PostsMsg),
    /// A message of the detail screen of this post. A result that arrives
    /// after the user left for another post is dropped by the id.
    Detail(u32, PostDetailMsg),
    NewPost(NewPostMsg),
    Back,
}

/// A screen on the navigation stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Posts,
    Detail(u32),
    NewPost,
}

impl Screen {
    /// The route key: unique while the screen is on the stack.
    fn key(self) -> String {
        match self {
            Self::Posts => "posts".to_owned(),
            Self::Detail(id) => format!("post-{id}"),
            Self::NewPost => "new-post".to_owned(),
        }
    }
}

/// The app: the dependencies, the view model of each open screen, and the
/// stack.
pub struct MvvmApp {
    dependencies: AppDependencies,
    posts: PostsViewModel,
    detail: Option<PostDetailViewModel>,
    new_post: Option<NewPostViewModel>,
    stack: Vec<Screen>,
}

impl MvvmApp {
    /// The app over the given dependencies: the real ones from `install`,
    /// fakes in tests.
    pub fn new(dependencies: AppDependencies) -> Self {
        Self {
            posts: PostsViewModel::new(dependencies.posts.clone(), dependencies.runtime.clone()),
            detail: None,
            new_post: None,
            stack: vec![Screen::Posts],
            dependencies,
        }
    }

    /// Registers the app with the framework. The hosts call this at startup.
    pub fn install() {
        set_app_factory(|| Self::new(AppDependencies::shared()));
    }

    fn open(&mut self, screen: Screen) -> Command<Msg> {
        let AppDependencies { runtime, posts } = self.dependencies.clone();
        self.stack.push(screen);
        match screen {
            Screen::Detail(id) => {
                let detail = self
                    .detail
                    .insert(PostDetailViewModel::new(id, posts, runtime));
                detail
                    .update(PostDetailMsg::Load)
                    .map(move |msg| Msg::Detail(id, msg))
            }
            Screen::NewPost => {
                self.new_post = Some(NewPostViewModel::new(posts, runtime));
                Command::none()
            }
            Screen::Posts => Command::none(),
        }
    }

    /// Leaves the top screen and drops its view model.
    fn close(&mut self) {
        match self.stack.pop() {
            Some(Screen::Detail(_)) => self.detail = None,
            Some(Screen::NewPost) => self.new_post = None,
            Some(Screen::Posts) => self.stack.push(Screen::Posts),
            None => {}
        }
    }
}

impl Component for MvvmApp {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            // Navigation messages are the app's: a view model never pushes.
            Msg::Posts(PostsMsg::Open(id)) => self.open(Screen::Detail(id)),
            Msg::Posts(PostsMsg::Compose) => self.open(Screen::NewPost),
            Msg::Posts(msg) => self.posts.update(msg).map(Msg::Posts),
            Msg::Detail(id, msg) => match &mut self.detail {
                Some(detail) if detail.state().id == id => {
                    detail.update(msg).map(move |msg| Msg::Detail(id, msg))
                }
                _ => Command::none(),
            },
            // A published post closes the form and joins the list.
            Msg::NewPost(NewPostMsg::Published(Ok(post))) => {
                self.close();
                self.posts.update(PostsMsg::Created(post)).map(Msg::Posts)
            }
            Msg::NewPost(msg) => match &mut self.new_post {
                Some(new_post) => new_post.update(msg).map(Msg::NewPost),
                None => Command::none(),
            },
            Msg::Back => {
                self.close();
                Command::none()
            }
        }
    }

    /// Not shown: with navigation, the first screen is the root.
    fn view(&self) -> Widget<Msg> {
        ui::posts::view::view(self.posts.state()).map(Msg::Posts)
    }
}

impl App for MvvmApp {
    fn init(&mut self) -> Command<Msg> {
        self.posts.update(PostsMsg::Load).map(Msg::Posts)
    }

    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }

    fn navigation(&self) -> Option<Navigation<Msg>> {
        let routes = self.stack.iter().map(|screen| Route::new(screen.key()));
        Some(Navigation::new(routes).on_back(Msg::Back))
    }

    fn screen(&self, key: &str) -> Option<Widget<Msg>> {
        let screen = *self.stack.iter().find(|screen| screen.key() == key)?;
        let scaffold = match screen {
            Screen::Posts => Scaffold::new()
                .app_bar(AppBar::new("Posts").action("New post", Msg::Posts(PostsMsg::Compose)))
                .body(ui::posts::view::view(self.posts.state()).map(Msg::Posts)),
            Screen::Detail(id) => Scaffold::new().app_bar(AppBar::new("Post")).body(
                ui::post_detail::view::view(self.detail.as_ref()?.state())
                    .map(move |msg| Msg::Detail(id, msg)),
            ),
            Screen::NewPost => Scaffold::new()
                .app_bar(AppBar::new("New post"))
                .body(ui::new_post::view::view(self.new_post.as_ref()?.state()).map(Msg::NewPost)),
        };
        Some(scaffold.into())
    }
}

// Lets `krabik watch` hand a rebuilt library to the running app. Views and
// view models reload; the repositories behind the trait objects keep the
// code they were built with until the app restarts.
krabik_ui_dsl::hot_reload!(MvvmApp);

/// Called by the iOS host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "C" fn example_mvvm_install() {
    MvvmApp::install();
}

/// Called by the Android host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_example_example_1mvvm_AppBridge_install<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {
    MvvmApp::install();
}

/// The app-level wiring: navigation and routing between view models. Each
/// layer tests its own logic in its file.
#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::core::error::AppError;
    use crate::core::task::test_runtime;
    use crate::data::repository::posts::FakeRepository;
    use crate::domain::post::{Post, PostDetail};
    use crate::ui::load::Load;

    fn app() -> MvvmApp {
        MvvmApp::new(AppDependencies {
            runtime: test_runtime(),
            posts: Arc::new(FakeRepository::with_posts(&["One", "Two"])),
        })
    }

    fn post(id: u32) -> Post {
        Post {
            id,
            author_id: 1,
            title: format!("Post {id}"),
            body: String::new(),
        }
    }

    #[test]
    fn starts_on_the_posts_and_loads_them() {
        let mut app = app();
        assert!(!app.init().is_none());
        assert!(app.posts.state().posts.is_loading());
        assert!(app.screen("posts").is_some());
    }

    #[test]
    fn opening_a_post_pushes_its_screen_and_loads_it() {
        let mut app = app();
        assert!(!app.update(Msg::Posts(PostsMsg::Open(2))).is_none());
        assert_eq!(app.stack, vec![Screen::Posts, Screen::Detail(2)]);
        assert!(app.screen("post-2").is_some());
        app.update(Msg::Back);
        assert_eq!(app.stack, vec![Screen::Posts]);
        assert!(app.detail.is_none());
        // Back on the root keeps the root.
        app.update(Msg::Back);
        assert_eq!(app.stack, vec![Screen::Posts]);
    }

    #[test]
    fn a_late_result_for_another_post_is_dropped() {
        let mut app = app();
        app.update(Msg::Posts(PostsMsg::Open(2)));
        let other = PostDetail {
            post: post(1),
            comments: Vec::new(),
        };
        app.update(Msg::Detail(1, PostDetailMsg::Loaded(Ok(other))));
        assert!(app.detail.as_ref().unwrap().state().detail.is_loading());
        app.update(Msg::Detail(
            2,
            PostDetailMsg::Loaded(Err(AppError::NotFound)),
        ));
        assert_eq!(
            app.detail.as_ref().unwrap().state().detail,
            Load::Failed(AppError::NotFound)
        );
    }

    #[test]
    fn a_published_post_closes_the_form_and_joins_the_list() {
        let mut app = app();
        app.update(Msg::Posts(PostsMsg::Loaded(Ok(
            crate::domain::post::Posts {
                items: vec![post(1)],
                from_cache: false,
            },
        ))));
        app.update(Msg::Posts(PostsMsg::Compose));
        assert_eq!(app.stack, vec![Screen::Posts, Screen::NewPost]);

        app.update(Msg::NewPost(NewPostMsg::Published(Ok(post(101)))));
        assert_eq!(app.stack, vec![Screen::Posts]);
        assert!(app.new_post.is_none());
        assert_eq!(app.posts.state().posts.ready().unwrap().items[0].id, 101);
    }
}
