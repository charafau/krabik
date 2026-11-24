//! Checks and requests the platform's runtime permissions.
//!
//! ```ignore
//! use krabik_permissions::{Permission, Permissions, Status};
//!
//! fn update(&mut self, msg: Msg) -> Command<Msg> {
//!     match msg {
//!         Msg::TakePhoto => Permissions::request(Permission::Camera, Msg::Camera),
//!         Msg::Camera(Ok(Status::Granted)) => { /* open the camera */ }
//!         Msg::Camera(Ok(Status::PermanentlyDenied)) => { /* explain, offer settings */ }
//!         Msg::Camera(_) => {}
//!     }
//!     Command::none()
//! }
//! ```
//!
//! The app declares what it uses, as for any native app: the permission in
//! its Android manifest (`android.permission.CAMERA`), and the usage
//! description in its iOS settings (`INFOPLIST_KEY_NSCameraUsageDescription`
//! in `project.yml`). A permission it does not declare is reported as
//! [`Status::NotDeclared`] instead of being asked for: iOS ends an app that
//! asks without a description.
//!
//! The module below is the plugin's whole API; `krabik plugin generate`
//! writes the Kotlin and Swift sides from it.

/// The plugin's API.
#[krabik_ui_dsl::plugin(channel = "krabik.permissions")]
pub mod api {
    /// Something the app needs the user's permission for.
    pub enum Permission {
        /// Taking photos and video. Android: `CAMERA`; iOS:
        /// `NSCameraUsageDescription`.
        Camera,
        /// Recording sound. Android: `RECORD_AUDIO`; iOS:
        /// `NSMicrophoneUsageDescription`.
        Microphone,
        /// The device's location while the app is in use. Android:
        /// `ACCESS_FINE_LOCATION` or `ACCESS_COARSE_LOCATION`; iOS:
        /// `NSLocationWhenInUseUsageDescription`.
        Location,
        /// Showing notifications. Android 13 and later: `POST_NOTIFICATIONS`;
        /// iOS needs no declaration.
        Notifications,
        /// Reading the user's photos. Android: `READ_MEDIA_IMAGES` (13 and
        /// later) or `READ_EXTERNAL_STORAGE`; iOS:
        /// `NSPhotoLibraryUsageDescription`.
        Photos,
    }

    /// Where a permission stands.
    pub enum Status {
        /// The app may use it.
        Granted,
        /// Not granted, and asking shows the platform's prompt.
        Denied,
        /// Not granted, and the platform will not ask again: only the system
        /// settings can change it. See `Permissions::open_settings`.
        PermanentlyDenied,
        /// A policy, such as parental controls, does not allow it. iOS only.
        Restricted,
        /// The app does not declare it, so it cannot be asked for; see the
        /// crate documentation.
        NotDeclared,
    }

    /// The permission calls.
    pub trait Permissions {
        /// The status of `permission`, without asking the user.
        fn check(permission: Permission) -> Status;
        /// Asks the user for `permission` when the platform allows it, and
        /// answers with the status that results.
        fn request(permission: Permission) -> Status;
        /// Opens the app's page in the system settings, where the user can
        /// change any permission.
        fn open_settings();
    }
}

pub use api::*;
