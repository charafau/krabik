//! Typed routes for krabik-ui-dsl apps, in the spirit of Flutter's
//! go_router: pages are an enum with a path each, and a [`Router`] in the
//! app's state turns the pages the user opened into the native screen
//! stack.
//!
//! ```
//! use krabik_router::{Router, Routes};
//!
//! #[derive(Clone, Debug, PartialEq, Routes)]
//! enum Page {
//!     #[route("/")]
//!     Home,
//!     #[route("/notes/:id")]
//!     Note { id: u32 },
//! }
//!
//! let mut router = Router::new(Page::Home);
//! router.push(Page::Note { id: 2 });
//! assert_eq!(router.current(), &Page::Note { id: 2 });
//! assert_eq!(Page::parse("/notes/2"), Some(Page::Note { id: 2 }));
//! assert_eq!(Page::from_url("myapp://notes/2"), Some(Page::Note { id: 2 }));
//! ```
//!
//! The app hands the router to the framework in `App::navigation` and builds
//! each screen in `App::screen`:
//!
//! ```ignore
//! fn navigation(&self) -> Option<Navigation<Msg>> {
//!     Some(self.router.navigation(|page| self.guard(page)).on_back(Msg::Back))
//! }
//!
//! fn screen(&self, key: &str) -> Option<Widget<Msg>> {
//!     Some(match self.router.page(key)? {
//!         Page::Home => home(self),
//!         Page::Note { id } => note(self, id),
//!     })
//! }
//! ```
//!
//! The guard passed to [`Router::navigation`] decides what is shown, for
//! example the login page while the user is signed out; tabs with a stack
//! each come from [`Router::tabs`]; deep links from `App::open_url` and
//! [`Routes::from_url`]. The package's README walks through all of it.

// Lets `#[derive(Routes)]`, which names this crate by its full path, work in
// its own tests too.
extern crate self as krabik_router;

mod router;
mod routes;
mod url;

pub use krabik_router_macros::Routes;
pub use krabik_ui_dsl::navigation::ScreenTransition;
pub use router::{MAX_REDIRECTS, Router};
pub use routes::Routes;

/// What `#[derive(Routes)]` generates code against. Not part of the API.
#[doc(hidden)]
pub mod __private {
    pub use crate::url::{encode, segments};
}
