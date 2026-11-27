//! The plugins page: one section per plugin the example depends on, each
//! with a short note on how an app uses it and a live demo.
//!
//! Every plugin is a crate. The app adds it to `rust/Cargo.toml` and runs
//! `krabik plugin sync`, which links the plugin's Kotlin and Swift sides into
//! the Android and iOS projects. From then on the plugin is plain Rust: a
//! plugin with a view is a widget, and a plugin without one answers through
//! a `Command` that comes back as a message.

use krabik_permissions::{Permission, Permissions, Status};
use krabik_rating::Rating;
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::plugin::PluginError;
use krabik_ui_dsl::ui::{Button, NativeView, Text, Widget, Wrap};
use krabik_video::VideoPlayer;
use krabik_webview::WebView;

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, caption, heading, page};

/// A page that needs no network, so the web view works offline.
const LOCAL_PAGE: &str = "data:text/html,<body style='font-family:sans-serif;padding:16px'><h2>Hello from a web view</h2><p>This page is a data URL.</p></body>";
/// A page from the network, to show that a new address loads a new page.
const REMOTE_PAGE: &str = "https://example.com";
const VIDEO_URL: &str = "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4";

#[derive(Clone, Debug, PartialEq)]
pub enum PluginsMsg {
    /// The user tapped a star, or a button set the rating.
    Stars(i32),
    /// The web view finished loading a page.
    Loaded(String),
    /// Show another page in the web view.
    OpenWebPage(&'static str),
    ShowVideo,
    HideVideo,
    VideoPlaying,
    VideoFailed,
    CheckPermission(Permission),
    AskPermission(Permission),
    /// The permissions plugin answered a check or a request.
    Permission(Permission, Result<Status, PluginError>),
    OpenSettings,
    SettingsOpened,
}

// State

/// The state of the plugins page.
pub struct PluginsState {
    stars: i32,
    /// The address the web view is told to show.
    web_page: &'static str,
    pages_loaded: u32,
    /// The address of the page the web view loaded last.
    last_page: Option<String>,
    /// `None` until the video is asked for: it comes from the network.
    video: Option<&'static str>,
    /// What the permissions plugin last answered.
    permission: String,
    /// The last status it answered, for the hint under the buttons.
    status: Option<Status>,
}

impl Default for PluginsState {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginsState {
    pub fn new() -> Self {
        Self {
            stars: 2,
            web_page: LOCAL_PAGE,
            pages_loaded: 0,
            last_page: None,
            video: None,
            permission: "not asked yet".to_owned(),
            status: None,
        }
    }

    pub fn update(&mut self, message: PluginsMsg) -> Command<PluginsMsg> {
        match message {
            PluginsMsg::Stars(stars) => self.stars = stars,
            PluginsMsg::Loaded(url) => {
                self.pages_loaded += 1;
                self.last_page = Some(url);
            }
            PluginsMsg::OpenWebPage(url) => self.web_page = url,
            PluginsMsg::ShowVideo => self.video = Some("loading"),
            PluginsMsg::HideVideo => self.video = None,
            PluginsMsg::VideoPlaying => self.video = Some("playing"),
            PluginsMsg::VideoFailed => self.video = Some("failed"),
            // A plugin without a view is called from `update`. The call runs
            // on the platform and its answer comes back as a message.
            PluginsMsg::CheckPermission(permission) => {
                return Permissions::check(permission, move |status| {
                    PluginsMsg::Permission(permission, status)
                });
            }
            PluginsMsg::AskPermission(permission) => {
                return Permissions::request(permission, move |status| {
                    PluginsMsg::Permission(permission, status)
                });
            }
            PluginsMsg::Permission(permission, answer) => {
                self.permission = match &answer {
                    Ok(status) => format!("{permission:?} {status:?}"),
                    Err(error) => format!("{permission:?} failed: {error}"),
                };
                self.status = answer.ok();
            }
            PluginsMsg::OpenSettings => {
                return Permissions::open_settings(|_| PluginsMsg::SettingsOpened);
            }
            PluginsMsg::SettingsOpened => {}
        }
        Command::none()
    }

    /// The content of the page, which goes into the scrolling frame every
    /// page shares.
    fn body(&self) -> Vec<Widget<PluginsMsg>> {
        let mut body = vec![
            caption(
                "Each plugin is a crate: add it to rust/Cargo.toml and run \
             `krabik plugin sync`, which links its Kotlin and Swift sides into the app.",
            )
            .into(),
        ];
        body.extend(self.rating());
        body.extend(self.web_view());
        body.extend(self.video());
        body.extend(self.permissions());
        body.extend(missing_view());
        body
    }

    fn rating(&self) -> Vec<Widget<PluginsMsg>> {
        vec![
            heading("Rating").into(),
            caption(
                "krabik-rating: a view plugin, drawn by Android's RatingBar and by \
                 star buttons on iOS. Rating::new(stars).on_changed(Msg::Rated) is a \
                 widget like any other; the app keeps the number of stars.",
            )
            .into(),
            Rating::new(self.stars)
                .on_changed(PluginsMsg::Stars)
                .width(240)
                .height(56)
                .into(),
            Text::new(format!("Stars: {}", self.stars))
                .color(COLOR_ACCENT)
                .into(),
            // The view follows the state the app gives it.
            Button::outlined("One star")
                .on_click(PluginsMsg::Stars(1))
                .into(),
        ]
    }

    fn web_view(&self) -> Vec<Widget<PluginsMsg>> {
        let last = self.last_page.as_deref().map_or("none yet", |url| {
            // a data URL is long; its scheme says enough
            if url.starts_with("data:") {
                "the local page"
            } else {
                url
            }
        });
        vec![
            heading("Web view").into(),
            caption(
                "krabik-webview: WebView::new(url).on_navigate(Msg::Loaded) shows a page \
                 and reports every page that finished loading. Giving it another url \
                 loads that page. Android needs the INTERNET permission for the network.",
            )
            .into(),
            WebView::new(self.web_page.into())
                .on_navigate(PluginsMsg::Loaded)
                .width_percent(1.0)
                .height(160)
                .corner_radius(12)
                .into(),
            Wrap::new()
                .spacing(8)
                .run_spacing(8)
                .child(Button::outlined("Local page").on_click(PluginsMsg::OpenWebPage(LOCAL_PAGE)))
                .child(
                    Button::outlined("example.com").on_click(PluginsMsg::OpenWebPage(REMOTE_PAGE)),
                )
                .width_percent(1.0)
                .into(),
            Text::new(format!("Pages loaded: {}", self.pages_loaded))
                .color(COLOR_ACCENT)
                .into(),
            caption(&format!("Last page: {last}")).into(),
        ]
    }

    fn video(&self) -> Vec<Widget<PluginsMsg>> {
        let mut section = vec![
            heading("Video").into(),
            caption(
                "krabik-video: VideoPlayer::new(url) plays as soon as it is loaded; \
                 .muted(Some(true)) and .looping(Some(false)) change that. on_playing and \
                 on_failed report back. The video is only asked for here: it comes from \
                 the network.",
            )
            .into(),
        ];
        match self.video {
            None => section.push(
                Button::outlined("Show a video")
                    .on_click(PluginsMsg::ShowVideo)
                    .into(),
            ),
            Some(state) => {
                section.push(
                    VideoPlayer::new(VIDEO_URL.into())
                        .muted(Some(true))
                        .on_playing(PluginsMsg::VideoPlaying)
                        .on_failed(PluginsMsg::VideoFailed)
                        .width_percent(1.0)
                        .height(190)
                        .corner_radius(12)
                        .into(),
                );
                section.push(
                    Text::new(format!("Video: {state}"))
                        .color(COLOR_ACCENT)
                        .into(),
                );
                // Leaving the view out of the tree removes the player.
                section.push(
                    Button::outlined("Hide the video")
                        .on_click(PluginsMsg::HideVideo)
                        .into(),
                );
            }
        }
        section
    }

    fn permissions(&self) -> Vec<Widget<PluginsMsg>> {
        vec![
            heading("Permissions").into(),
            caption(
                "krabik-permissions: a plugin without a view. Permissions::check and \
                 Permissions::request return a Command; the answer comes back as a \
                 message. The app declares what it asks for: the camera is in the \
                 Android manifest and, as INFOPLIST_KEY_NSCameraUsageDescription, in \
                 ios/project.yml. The microphone is not, so it is NotDeclared.",
            )
            .into(),
            Wrap::new()
                .spacing(8)
                .run_spacing(8)
                .child(
                    Button::outlined("Camera status")
                        .on_click(PluginsMsg::CheckPermission(Permission::Camera)),
                )
                .child(
                    Button::outlined("Ask for the camera")
                        .on_click(PluginsMsg::AskPermission(Permission::Camera)),
                )
                .child(
                    Button::outlined("Ask for the microphone")
                        .on_click(PluginsMsg::AskPermission(Permission::Microphone)),
                )
                .child(Button::outlined("Open settings").on_click(PluginsMsg::OpenSettings))
                .width_percent(1.0)
                .into(),
            Text::new(format!("Permission: {}", self.permission))
                .color(COLOR_ACCENT)
                .into(),
            caption(status_hint(self.status)).into(),
        ]
    }
}

/// What an app would do next with the status the plugin answered.
fn status_hint(status: Option<Status>) -> &'static str {
    match status {
        None => "Check a permission, or ask for it.",
        Some(Status::Granted) => "Granted: the app may use it now.",
        Some(Status::Denied) => "Denied: asking again shows the platform's prompt.",
        Some(Status::PermanentlyDenied) => {
            "Permanently denied: only the system settings can change it; offer Open settings."
        }
        Some(Status::Restricted) => "Restricted by a policy, such as parental controls.",
        Some(Status::NotDeclared) => {
            "Not declared: add it to the manifest and project.yml before asking."
        }
    }
}

/// What a view plugin that is not linked looks like: an empty view, so a
/// forgotten `krabik plugin sync` shows instead of crashing the app.
fn missing_view() -> Vec<Widget<PluginsMsg>> {
    vec![
        heading("A plugin that is not linked").into(),
        caption("A name nothing is registered under shows an empty view:").into(),
        NativeView::new("no-such-view")
            .width_percent(1.0)
            .height(24)
            .background(COLOR_SURFACE)
            .accessibility_label("Missing view")
            .into(),
    ]
}

// View

pub fn view(state: &PluginsState) -> Widget<PluginsMsg> {
    page(
        "Plugins",
        "Crates that bring native code: views drawn by Kotlin and Swift, and calls into the platform.",
        state.body(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_builds_and_the_state_follows_the_messages() {
        let mut demo = PluginsState::new();
        assert!(!demo.body().is_empty());

        demo.update(PluginsMsg::Stars(4));
        assert_eq!(demo.stars, 4);

        demo.update(PluginsMsg::Loaded(LOCAL_PAGE.into()));
        demo.update(PluginsMsg::OpenWebPage(REMOTE_PAGE));
        demo.update(PluginsMsg::Loaded(REMOTE_PAGE.into()));
        assert_eq!(demo.pages_loaded, 2);
        assert_eq!(demo.web_page, REMOTE_PAGE);
        assert_eq!(demo.last_page.as_deref(), Some(REMOTE_PAGE));

        demo.update(PluginsMsg::ShowVideo);
        assert_eq!(demo.video, Some("loading"));
        demo.update(PluginsMsg::VideoPlaying);
        assert_eq!(demo.video, Some("playing"));
        assert!(!demo.body().is_empty());
        demo.update(PluginsMsg::HideVideo);
        assert_eq!(demo.video, None);

        demo.update(PluginsMsg::Permission(
            Permission::Camera,
            Ok(Status::PermanentlyDenied),
        ));
        assert_eq!(demo.permission, "Camera PermanentlyDenied");
        assert_eq!(demo.status, Some(Status::PermanentlyDenied));
        assert!(!demo.body().is_empty());
    }
}
