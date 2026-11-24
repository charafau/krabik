//! Plugins: native code that ships in its own crate, next to the Rust API
//! that reaches it.
//!
//! A plugin is a Rust crate with a `android/` Gradle module and an `ios/`
//! folder of Swift sources. Its API is written once, in Rust, inside a module
//! marked with `#[krabik_ui_dsl::plugin]`:
//!
//! ```ignore
//! #[krabik_ui_dsl::plugin(channel = "krabik.permissions")]
//! pub mod api {
//!     pub enum Permission { Camera, Microphone }
//!     pub enum Status { Granted, Denied }
//!
//!     pub trait Permissions {
//!         fn check(permission: Permission) -> Status;
//!         fn request(permission: Permission) -> Status;
//!     }
//! }
//! ```
//!
//! The attribute turns the trait into functions that return a
//! [`Command`](crate::command::Command), so an application asks for a
//! permission the way it asks for any other work:
//!
//! ```ignore
//! Msg::AskCamera => Permissions::request(Permission::Camera, Msg::Camera),
//! Msg::Camera(Ok(Status::Granted)) => { ... }
//! ```
//!
//! `krabik plugin generate` writes the Kotlin and Swift side from the same
//! module: the types, an interface the plugin implements, and the code that
//! reads the arguments and writes the answer. `krabik plugins sync` links
//! every plugin an application depends on into its Android and iOS projects.
//!
//! Arguments and answers cross as the platform's own objects: Rust calls a
//! generated Kotlin or Swift bridge through JNI or the Objective-C runtime,
//! with numbers unboxed, strings as `String`/`NSString`, structs as real
//! instances; see [`NativeValue`]. A call is made by the session on the UI
//! thread, because most platform APIs (a permission dialog, the photo
//! picker) must be started there; the answer can come from any thread.
//!
//! See `docs/design/plugins.md` for the whole design and
//! `docs/recipes/write-a-plugin.md` for a walk-through.

// Only the platforms answer calls; the module stays compiled everywhere so
// its tests run on the host.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) mod transport;

pub mod native;

pub use native::{NativeObject, NativeValue};

#[cfg(test)]
mod tests;

use std::fmt;

/// Why a call into a plugin did not produce an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginError {
    /// No native code answers on this channel: the plugin's Android module
    /// or Swift sources are not part of the app. Run `krabik plugins sync`.
    MissingPlugin {
        /// The channel that had no plugin.
        channel: String,
    },
    /// The plugin's native code reported a failure.
    Native {
        /// A short machine-readable reason chosen by the plugin.
        code: String,
        /// A description for people.
        message: String,
    },
    /// The answer did not have the type the API declares: the generated
    /// Kotlin or Swift is older than the Rust side. Run
    /// `krabik plugin generate` in the plugin.
    Decode(String),
}

impl PluginError {
    /// The code a platform answers with when nothing is registered under a
    /// channel; its message is the channel.
    #[cfg_attr(
        not(any(test, target_os = "android", target_os = "ios")),
        allow(dead_code)
    )]
    pub(crate) const MISSING_PLUGIN: &'static str = "missing_plugin";
}

impl fmt::Display for PluginError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPlugin { channel } => write!(
                formatter,
                "no plugin is registered under \"{channel}\"; run `krabik plugins sync`"
            ),
            Self::Native { code, message } => write!(formatter, "{code}: {message}"),
            Self::Decode(reason) => write!(formatter, "unexpected answer from a plugin: {reason}"),
        }
    }
}

impl std::error::Error for PluginError {}

/// What the code `#[plugin]` generates calls. Not a stable API.
#[doc(hidden)]
pub mod __private {
    use std::fmt;
    use std::marker::PhantomData;
    use std::sync::Arc;

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub use super::native::HostValue;
    #[cfg(target_os = "ios")]
    pub use super::native::Keep;
    #[cfg(target_os = "android")]
    pub use super::native::android;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub use super::native::host;
    #[cfg(target_os = "ios")]
    pub use super::native::ios;
    pub use super::native::{NativeArgs, Target};

    use super::native::{Invocation, NativeObject, NativeValue, TypedProps};
    use crate::command::{Command, Subscription};
    use crate::message::Handler;
    use crate::widget::{RawWidget, Widget, WidgetKind};
    use crate::widgets::{LeafWidget, NativeEvent, NativeView};

    use super::PluginError;

    /// A `&'static CStr` from bytes that end in their only nul.
    pub const fn cstr(bytes: &'static [u8]) -> &'static std::ffi::CStr {
        match std::ffi::CStr::from_bytes_with_nul(bytes) {
            Ok(string) => string,
            Err(_) => panic!("a C string ends in its only nul"),
        }
    }

    /// A call into the plugin's bridge method `target` with `args`.
    pub fn call<A, R, M>(
        target: &'static Target,
        args: A,
        message: impl FnOnce(Result<R, PluginError>) -> M + Send + 'static,
    ) -> Command<M>
    where
        A: NativeArgs,
        R: NativeValue,
        M: Send + 'static,
    {
        Command::platform(Box::new(Invocation { target, args }), move |answer| {
            message(answer.and_then(|object| object.decode()))
        })
    }

    /// A stream from the plugin's bridge method `target` with `args`.
    pub fn stream<A, R, M>(
        key: impl Into<String>,
        target: &'static Target,
        args: A,
        message: impl Fn(Result<R, PluginError>) -> M + Send + Sync + 'static,
    ) -> Subscription<M>
    where
        A: NativeArgs,
        R: NativeValue,
        M: Send + 'static,
    {
        Subscription::platform(key, Arc::new(Invocation { target, args }), move |item| {
            message(item.and_then(|object| object.decode()))
        })
    }

    /// Turns the value of one event into a message, or into nothing when
    /// the value is not of the event's type.
    type EventHandler<M> = Arc<dyn Fn(&NativeObject) -> Option<M> + Send + Sync>;

    /// The event handlers of a plugin's view, by event name.
    pub struct ViewEvents<M> {
        handlers: Vec<(&'static str, EventHandler<M>)>,
        message: PhantomData<fn() -> M>,
    }

    impl<M> Default for ViewEvents<M> {
        fn default() -> Self {
            Self {
                handlers: Vec::new(),
                message: PhantomData,
            }
        }
    }

    impl<M> ViewEvents<M> {
        /// Reports event `name`, whose value is a `T`, as the message
        /// `message` makes. A later handler for the same name replaces the
        /// earlier one.
        pub fn on<T: NativeValue>(
            &mut self,
            name: &'static str,
            message: impl Fn(T) -> M + Send + Sync + 'static,
        ) {
            self.handlers.retain(|(existing, _)| *existing != name);
            self.handlers.push((
                name,
                Arc::new(move |object| match object.decode() {
                    Ok(value) => Some(message(value)),
                    Err(error) => {
                        crate::log::error(&format!(
                            "a plugin view sent event \"{name}\" with an unexpected value: {error}"
                        ));
                        None
                    }
                }),
            ));
        }
    }

    /// The description of an empty view of the plugin view `name`.
    pub fn view(name: &str) -> RawWidget {
        NativeView::<()>::new(name).0
    }

    /// Gives a plugin view its properties and events.
    pub fn finish_view<M: 'static, P>(
        mut raw: RawWidget,
        props: P,
        events: ViewEvents<M>,
    ) -> Widget<M>
    where
        P: NativeValue + PartialEq + fmt::Debug,
    {
        if let WidgetKind::Leaf(LeafWidget::NativeView(view)) = &mut raw.kind {
            view.typed = Some(TypedProps::new(props));
            if !events.handlers.is_empty() {
                let handlers = events.handlers;
                view.on_named_event = Handler::filter(move |event: NativeEvent| {
                    let (_, handler) = handlers.iter().find(|(name, _)| *name == event.name)?;
                    handler(&event.value)
                });
            }
        }
        Widget::from_raw(raw)
    }
}
