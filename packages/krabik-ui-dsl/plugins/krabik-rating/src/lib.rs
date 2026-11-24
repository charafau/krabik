//! A row of stars the user can tap, drawn by each platform: Android's
//! `RatingBar`, and star buttons on iOS.
//!
//! ```ignore
//! use krabik_rating::Rating;
//!
//! Rating::new(self.stars)
//!     .on_changed(Msg::Rated)
//!     .width(240)
//!     .height(56)
//! ```
//!
//! The module below is the plugin's whole API; `krabik plugin generate`
//! writes the Kotlin and Swift sides from it.

/// The plugin's API.
#[krabik_ui_dsl::plugin(channel = "krabik.rating")]
pub mod api {
    /// A row of stars the user can tap.
    #[view]
    pub struct Rating {
        /// How many stars are filled.
        #[arg]
        pub stars: i32,
        /// How many stars there are; five unless given.
        pub out_of: Option<i32>,
        /// The user tapped a star; how many stars are filled now.
        #[event]
        pub changed: i32,
    }
}

pub use api::*;
