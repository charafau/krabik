//! The [`Routes`] trait: an app's pages, each at a path.

use krabik_ui_dsl::navigation::ScreenTransition;

use crate::url::{segments, url_path};

/// An app's pages, each shown at a path such as `/notes/2`.
///
/// Derive it on an enum with `#[derive(Routes)]`; every variant names its
/// path with `#[route("/notes/:id")]`, and `:id` is read into the variant's
/// field `id`. See the crate documentation.
///
/// The path of a page is also its key in the native screen stack, so two
/// different pages always have two different paths.
pub trait Routes: Clone + PartialEq + Sized {
    /// The page at `path`, or `None` when no route matches. A query string,
    /// a fragment and a trailing `/` are ignored.
    fn parse(path: &str) -> Option<Self>;

    /// The page's path, with its parameters filled in and percent-encoded.
    fn path(&self) -> String;

    /// How the page's screen arrives: `#[route("…", transition = Fade)]`.
    fn transition(&self) -> ScreenTransition {
        ScreenTransition::Slide
    }

    /// The page one level up: the page at the longest part of this page's
    /// path that is a route. `/notes/2/edit` is under `/notes/2`, which is
    /// under `/notes`, which is under `/`. `None` for a top-level page.
    fn parent(&self) -> Option<Self> {
        let path = self.path();
        let segments = segments(&path);
        (0..segments.len()).rev().find_map(|length| {
            let prefix = format!("/{}", segments[..length].join("/"));
            Self::parse(&prefix)
        })
    }

    /// The page with every page above it, the top-level one first: the
    /// stack [`Router::go`](crate::Router::go) shows for it.
    fn chain(&self) -> Vec<Self> {
        let mut chain = vec![self.clone()];
        while let Some(parent) = chain.last().and_then(Self::parent) {
            chain.push(parent);
        }
        chain.reverse();
        chain
    }

    /// Whether this page is `ancestor` or below it by path:
    /// `/account/billing` is under `/account`. A guard uses it to protect
    /// a whole section.
    fn is_under(&self, ancestor: &Self) -> bool {
        let own = segments(&self.path());
        let theirs = segments(&ancestor.path());
        own.starts_with(&theirs)
    }

    /// The page a URL opens, such as a deep link: `myapp://notes/2` and
    /// `https://example.com/notes/2` are both `/notes/2`.
    fn from_url(url: &str) -> Option<Self> {
        Self::parse(&url_path(url))
    }
}
