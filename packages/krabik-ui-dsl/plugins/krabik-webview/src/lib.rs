//! A web page inside the application: Android's `android.webkit.WebView`
//! and `WKWebView` on iOS.
//!
//! ```rust
//! use krabik_ui_dsl::ui::Widget;
//! use krabik_webview::WebView;
//! # #[derive(Clone, Debug, PartialEq)] enum Msg { Visited(String) }
//!
//! let help: Widget<Msg> = WebView::new("https://example.com/help".into())
//!     .height(400)
//!     .on_navigate(Msg::Visited)
//!     .into();
//! ```
//!
//! An Android application needs the `INTERNET` permission in its manifest
//! to load anything from the network.
//!
//! The module below is the plugin's whole API; `krabik plugin generate`
//! writes the Kotlin and Swift sides from it.

/// The plugin's API.
#[krabik_ui_dsl::plugin(channel = "krabik.webview")]
pub mod api {
    /// A web page inside the application: the platform's web view.
    ///
    /// It shows `url` and loads another page when the application says
    /// another address. Pages the user reached by following links are left
    /// alone until then.
    #[view]
    pub struct WebView {
        /// The address of the page to show.
        #[arg]
        pub url: String,
        /// Whether pages may run JavaScript; they may unless this is
        /// `Some(false)`.
        pub javascript: Option<bool>,
        /// The address of each page that finished loading, including the
        /// ones the user reached by following links.
        #[event]
        pub navigate: String,
    }
}

pub use api::*;

impl<M> WebView<M> {
    /// Turns JavaScript off; it is on unless this is called.
    pub fn without_javascript(self) -> Self {
        self.javascript(Some(false))
    }
}
