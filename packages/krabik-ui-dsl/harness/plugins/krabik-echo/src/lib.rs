//! A plugin that exists to test the bridge: its native sides send back what
//! they are given, so a test can check that every kind of value crosses
//! from Rust to Kotlin or Swift and back unchanged.

/// The plugin's API.
#[krabik_ui_dsl::plugin(channel = "krabik.echo")]
pub mod api {
    use std::collections::HashMap;

    /// An enum, crossing as a Kotlin enum constant or a Swift `@objc` enum.
    pub enum Mood {
        Calm,
        Busy,
        Away,
    }

    /// A struct inside another one.
    pub struct Inner {
        pub label: String,
    }

    /// One field of every kind the bridge carries.
    pub struct Everything {
        pub flag: bool,
        pub small: i32,
        pub big: i64,
        pub ratio: f64,
        pub text: String,
        pub bytes: Vec<u8>,
        pub numbers: Vec<i32>,
        pub words: Vec<String>,
        pub maybe_text: Option<String>,
        pub maybe_number: Option<i32>,
        pub maybe_bytes: Option<Vec<u8>>,
        pub table: HashMap<String, i64>,
        pub mood: Mood,
        pub moods: Vec<Option<Mood>>,
        pub inner: Inner,
        pub inners: Vec<Inner>,
        pub maybe_inner: Option<Inner>,
    }

    /// Calls that answer with what they were given.
    pub trait Echo {
        /// Answers with `value`, its fields `flag`, `small`, `big`, `ratio`,
        /// `mood` and `maybe_number` replaced by the arguments of the same
        /// name, which cross unboxed.
        fn echo(
            value: Everything,
            flag: bool,
            small: i32,
            big: i64,
            ratio: f64,
            mood: Mood,
            maybe_number: Option<i32>,
        ) -> Everything;
        /// Fails with the code `refused` and `reason` as the message.
        fn refuse(reason: String);
        /// Sends 1, 2, … up to `count`, from another thread.
        #[stream]
        fn count(count: i32) -> i32;
    }
}

pub use api::*;
