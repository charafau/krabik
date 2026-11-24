//! A video from an address, played by each platform: Android's
//! `VideoView`, and an `AVPlayerLayer` on iOS.
//!
//! ```rust
//! use krabik_ui_dsl::ui::Widget;
//! use krabik_video::VideoPlayer;
//! # #[derive(Clone, Debug, PartialEq)] enum Msg { Playing, Failed }
//! # let video_url = String::from("https://example.com/clip.mp4");
//!
//! let video: Widget<Msg> = VideoPlayer::new(video_url)
//!     .muted(Some(true))
//!     .on_playing(Msg::Playing)
//!     .on_failed(Msg::Failed)
//!     .height(220)
//!     .into();
//! ```
//!
//! An Android application needs the `INTERNET` permission in its manifest
//! to play anything from the network.
//!
//! The module below is the plugin's whole API; `krabik plugin generate`
//! writes the Kotlin and Swift sides from it.

/// The plugin's API.
#[krabik_ui_dsl::plugin(channel = "krabik.video")]
pub mod api {
    /// A video that starts playing as soon as it is loaded.
    #[view]
    pub struct VideoPlayer {
        /// The address of the video.
        #[arg]
        pub url: String,
        /// Whether the video starts again at its end; it does unless this
        /// is `Some(false)`.
        pub looping: Option<bool>,
        /// Whether the video plays without sound; it has sound unless this
        /// is `Some(true)`.
        pub muted: Option<bool>,
        /// The video was loaded and started playing.
        #[event]
        pub playing: (),
        /// The video could not be loaded or played.
        #[event]
        pub failed: (),
    }
}

pub use api::*;
