# 1. Your first app

This chapter explains what the framework is and builds the smallest possible app with it: a
number and two buttons, with its state and its view in separate files. You will meet the `Component` trait (state, messages, `update`, `view`), the `App` trait
and `set_app_factory`, and you will test the app on your own machine with no phone or emulator.
At the end you will understand the loop every krabik app runs in, which the rest of the tutorial
builds on.

## What the framework is

`krabik-ui-dsl` is a mobile UI framework written in Rust. Your app is a Rust library. It holds all
of the state and describes what the screen should look like for that state. The framework lays
that description out with [Taffy](https://github.com/DioxusLabs/taffy), a flexbox engine, and
draws it with real native widgets: `TextView`, `Button`, `RecyclerView` and friends on Android,
`UILabel`, `UIButton`, `UICollectionView` and friends on iOS. There is no web view and no custom
drawing. In that respect it works like React Native, with Rust in the place of JavaScript.

The division of work is strict. Rust decides everything: what is on screen, which screen is on
top, whether a dialog is open. The Kotlin and Swift code only carries those decisions out and
reports back what the user did ("this button was pressed", "this field now contains `abc`"). The
module documentation of the crate says it in one paragraph:

```rust,ignore
//! An application implements [`Component`] (state, messages, `update`, `view`)
//! and [`App`], builds its view from the widgets in [`ui`], and registers
//! itself with [`set_app_factory`]. The [`engine`] turns each view into a tree,
//! lays it out with Taffy and diffs it against the previous one; the platform
//! renderer applies the resulting operations to native views and reports
//! events back as the application's messages.
```

(from `rust/src/lib.rs`)

## Creating the project

The tutorial builds one app, called Notes. The `krabik` command line tool creates it. Install the
tool from a checkout of this repository (see the [CLI's README](../../../krabik-cli/README.md)
for what it needs), then run this in any directory you like:

```sh
krabik create notes
```

Run without a name, `krabik create` asks for one, and for the package prefix of the app id
(`com.example` unless you type another). Pressing Enter takes the grey suggestion. The answers are
checked as you type them, with the same rules as the command line.

An app has three parts, each in its own directory:

```text
notes/
  rust/      the app itself: a Rust library crate
  android/   a small Gradle project that hosts it
  ios/       a small Xcode project that hosts it
```

For the first nine chapters you only need `rust/`. Everything in it runs and can be tested on your
development machine. The two host projects, and the commands that put the app on an emulator
(`krabik run`) and reload it while you edit (`krabik watch`), come in
[chapter 10](10-running-on-android-and-ios.md). Nothing stops you from reading that chapter first
and watching the app change on a device as you follow the others.

`notes/rust/Cargo.toml` was written for you:

```toml
[package]
name = "notes"
version = "0.1.0"
edition = "2024"

[lib]
# The staticlib is linked into the iOS app, the cdylib is loaded by the
# Android app.
crate-type = ["staticlib", "cdylib"]

[dependencies]
# The framework is used from a local krabik checkout. `hot-reload` lets
# `krabik watch` put new code into the running app during development.
krabik-ui-dsl = { path = "/path/to/krabik/packages/krabik-ui-dsl/rust", features = ["hot-reload"] }
jni = "0.22"

# The crate is a project of its own. The empty table keeps cargo from
# adopting a workspace in a directory above.
[workspace]
```

The framework is an ordinary path dependency: your crate compiles it in, so the native library
that ends up on the phone contains both your app and the framework. The path is the absolute
location of the krabik checkout on your machine, because the framework is not published anywhere
yet. `jni` and the `hot-reload` feature are explained in chapter 10; neither matters before.

`notes/rust/src` already contains a small app: one sample screen with a number and two buttons.
It is split over three files, and the rest of this chapter explains them:

```text
rust/src/
  lib.rs              SampleApp: connects the state to the view, plus the entry points
  theme.rs            the app's colors and type scale (chapter 7)
  sample/
    mod.rs            names the two files below
    state.rs          SampleState, the SampleMsg messages and update: no widgets
    view.rs           SampleView: draws the state, changes nothing
```

`lib.rs` also has a few lines this chapter does not cover: `impl Default`, a `hot_reload!` line and
two install functions. Leave them where they are; chapter 10 explains them.

> **Without the CLI.** A crate is all the first nine chapters need. `mkdir -p notes/rust/src`
> inside `packages/krabik-ui-dsl`, a `Cargo.toml` like the one above with
> `krabik-ui-dsl = { path = "../../rust" }` as its only dependency, and the complete code at the
> end of this chapter as `src/lib.rs` work just as well. `example-todo-minimal/rust/Cargo.toml` is such a file.

## A component: state, messages, update, view

Everything in a krabik app is a *component*. A component has four parts:

1. **State**: a plain Rust struct. Here it is `SampleState`, one number.
2. **A message type**: an enum that lists everything that can happen to the component. Here
   `SampleMsg`: the user pressed "+1", or the user pressed "Reset".
3. **`update`**: takes one message and changes the state.
4. **`view`**: looks at the state and returns a description of the UI. Here `SampleView`.

The generated app keeps the first three in `sample/state.rs` and the fourth in `sample/view.rs`, so
the logic never touches widgets and the view never changes data. `SampleApp` in `lib.rs` is the
component the framework sees; it only passes messages to the state and the state to the view.

The trait is short enough to quote whole:

```rust,ignore
/// A piece of UI with its own state and messages.
pub trait Component {
    /// Everything that can happen to this component.
    type Msg: 'static;

    /// Applies a message to the state. The UI is rebuilt afterwards.
    fn update(&mut self, msg: Self::Msg) -> Command<Self::Msg>;

    /// Describes the UI for the current state.
    fn view(&self) -> Widget<Self::Msg>;
}
```

(from `rust/src/app.rs`)

Note the signatures. `view` takes `&self`: it cannot change anything, it can only describe.
`update` takes `&mut self`: it can only change state, it cannot touch the screen. The framework
connects the two.

`update` returns a `Command`, which describes work to do off the UI thread, such as a network
request. Nothing in the first ten chapters needs one, so every `update` you will see ends with
`Command::none()`. Chapter 11 explains what else it can return.

The state comes first, `notes/rust/src/sample/state.rs`:

```rust,ignore
use krabik_ui_dsl::command::Command;

/// Everything the user can do on the sample screen.
#[derive(Clone, Debug, PartialEq)]
pub enum SampleMsg {
    Increment,
    Reset,
}

/// The data the sample screen shows.
#[derive(Debug, Default)]
pub struct SampleState {
    count: i64,
}

impl SampleState {
    pub fn new() -> Self {
        Self::default()
    }

    /// The number the screen shows.
    pub fn count(&self) -> i64 {
        self.count
    }

    pub fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {
        match msg {
            SampleMsg::Increment => self.count += 1,
            SampleMsg::Reset => self.count = 0,
        }
        Command::none()
    }
}
```

Nothing here imports a widget. `count` is private, so only `update` changes it; the view reads it
through `count()`.

The view, `notes/rust/src/sample/view.rs`:

```rust,ignore
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{Button, Color, Column, Text, TextRole, Widget};
use krabik_ui_dsl::view;

use super::{SampleMsg, SampleState};

/// The sample screen's UI.
pub struct SampleView;

impl SampleView {
    pub fn render(state: &SampleState) -> Widget<SampleMsg> {
        view! {
            Scaffold(app_bar: AppBar::new("notes")) {
                Column(padding: 24, spacing: 12) {
                    Text(
                        format!("Count: {}", state.count()),
                        style: TextRole::HeadlineMedium,
                        color: Color::PRIMARY,
                    )
                    Button::filled("+1", on_click: SampleMsg::Increment)
                    Button::outlined("Reset", on_click: SampleMsg::Reset)
                }
            }
        }
    }
}
```

`render` takes `&SampleState`: like `view` it can only describe, never change.

`view!` is a macro, and it is only syntax: a node's settings go in its parentheses and its
children in its braces. It expands to plain builder calls. This is the same `render` written with
them, and the form the next chapters use until [chapter 8](08-the-view-macro.md) comes back to the
macro:

```rust,ignore
pub fn render(state: &SampleState) -> Widget<SampleMsg> {
    Scaffold::new()
        .app_bar(AppBar::new("notes"))
        .body(
            Column::new()
                .padding(24)
                .spacing(12)
                .child(
                    Text::new(format!("Count: {}", state.count()))
                        .style(TextRole::HeadlineMedium)
                        .color(Color::PRIMARY),
                )
                .child(Button::filled("+1").on_click(SampleMsg::Increment))
                .child(Button::outlined("Reset").on_click(SampleMsg::Reset)),
        )
        .into()
}
```

And `notes/rust/src/lib.rs`, which joins them (the generated file also imports two `jni` types for
the install functions):

```rust,ignore
mod sample;
mod theme;

use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Theme, ThemeMode, Widget};
use sample::{SampleMsg, SampleState, SampleView};

/// The app: it owns the state and hands messages and rendering to the
/// sample screen.
pub struct SampleApp {
    state: SampleState,
}

impl SampleApp {
    pub fn new() -> Self {
        Self { state: SampleState::new() }
    }

    /// Registers the app with the framework. The host calls this at startup.
    pub fn install() {
        set_app_factory(Self::new);
    }
}

impl Component for SampleApp {
    type Msg = SampleMsg;

    fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {
        self.state.update(msg)
    }

    fn view(&self) -> Widget<SampleMsg> {
        SampleView::render(&self.state)
    }
}

impl App for SampleApp {
    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }
}
```

`mod sample;` brings in `sample/mod.rs`, which declares `state` and `view` and re-exports their
types. `mod theme;` brings in the theme from `rust/src/theme.rs`. A bigger app adds one module like
`sample` per screen; chapter 4 shows how a parent passes messages to child components.

Read the builder form of `SampleView::render` slowly, because every screen in this tutorial is
written the same way.

- `Scaffold::new()` is the screen. Its app bar is native: the platform draws the bar and its
  title, and the scaffold's `body` is the content under it. A scaffold has more slots (a floating
  action button, a drawer, a bottom navigation bar, a snackbar); chapters 5 and 6 use them.
- `Column::new()` creates a vertical container. `.padding(24)` and `.spacing(12)` are layout
  settings in logical points (dp on Android, points on iOS). Chapter 2 covers layout.
- `.child(...)` appends a child. `Text::new(...)` is a label. `.style(TextRole::HeadlineMedium)`
  gives it the theme's headline style instead of a size written by hand; `.size(24).bold()` would
  work too.
- `Color::PRIMARY` is a role of the app's theme, not a value. `App::theme` returns the theme:
  the `LIGHT` and `DARK` palettes from `rust/src/theme.rs`, and a mode. `ThemeMode::System`
  shows the palette of the appearance the device is in; `ThemeMode::Light` or `ThemeMode::Dark`
  would always show one. Every color the framework paints follows it: the page, the text, the
  filled and the outlined button, and the native app bar. The theme also carries the app's type
  scale, `TYPOGRAPHY`, which `TextRole`s refer to. Chapter 7 covers colors, the theme and
  typography.
- `Button::filled("+1").on_click(SampleMsg::Increment)` is the important line. The button does not get a
  callback. It gets a *value*: the message to send when it is pressed.
- `.into()` converts the finished `Scaffold` into a `Widget<SampleMsg>`, the type `render` and
  `view` return.

Every widget is a *builder*: a value you create with `new`, configure with chained methods, and
hand to a parent with `child`. Nothing native exists yet when `render` returns. A `Widget` is a
plain description, cheap to build and to throw away.

### Why messages are values

`Widget<Msg>` carries the message type as a type parameter. A `Button<Msg>` can only be given a
`Msg`, and a `Column<Msg>` only accepts children that send `Msg`. So the compiler checks every
event in the app: you cannot attach a message from another screen by mistake, and when you add a
variant to `Msg` the `match` in `update` stops compiling until you handle it.

An earlier version of this framework used string actions (`"counter:increment"`) that `update`
matched at run time. A typo there compiled and did nothing. Typed messages replaced that; the
restructure is commit `4408bdf` in `git log`.

Two requirements on `Msg` follow from how handlers are stored. `on_click` takes the message by
value and gives a copy to `update` on every click, so `Msg` must be `Clone`. The handler is kept
behind an `Arc<dyn Fn(..) + Send + Sync>` (see `Handler` in `rust/src/message.rs`), so `Msg` must
be `Send + Sync`, which any enum of plain data is. This is the generated signature
(`rust/macros/src/widget.rs` writes it for every `Handler<()>` field of a widget):

```rust,ignore
pub fn on_click(mut self, message: M) -> Self
where
    M: Clone + Send + Sync + 'static,
```

Deriving `Clone, Debug, PartialEq` on every message enum is a good habit. `Debug` and `PartialEq`
are not required by the framework, but tests want them.

## `App` and `set_app_factory`

`Component` describes a piece of UI. `App` marks the one component at the root and adds the hooks
for the app's theme and for native navigation, dialogs and sheets around it:

```rust,ignore
pub trait App: Component + Send + 'static {
    fn theme(&self) -> Theme { Theme::DEFAULT }
    fn navigation(&self) -> Option<Navigation<Self::Msg>> { None }
    fn screen(&self, _key: &str) -> Option<Widget<Self::Msg>> { None }
    fn dialog(&self) -> Option<Dialog<Self::Msg>> { None }
    fn sheet(&self) -> Option<BottomSheet<Self::Msg>> { None }
    fn back(&self) -> Option<Self::Msg> { None }
}
```

(from `rust/src/app.rs`, doc comments removed)

Every method has a default, so `impl App for SampleApp {}` would be a complete single-screen app;
the sample only overrides `theme`. The other hooks are the subject of chapters 5 and 6. The `Send` bound means your state struct must be
safe to move to another thread; a struct of plain data is.

The framework cannot know your type, so you tell it how to create your app:

```rust,ignore
pub fn set_app_factory<A: App>(factory: impl Fn() -> A + Send + Sync + 'static) {
    let _ = APP_FACTORY.set(Box::new(move || Box::new(factory())));
}
```

(from `rust/src/app.rs`)

It takes a *factory* (a function that makes an app), not an app, because the native side may need
more than one instance: "each activity or scene then gets its own instance", as the doc comment
says. The factory is stored in a `OnceLock`, so only the first call counts; later calls are
ignored. If a native view is created before any factory is registered, `create_app` panics with
"no application registered; call set_app_factory before creating a root view". The host projects
in chapter 10 call your `install` function first thing at startup to avoid that.

## The update loop

Here is what happens from a tap to a changed label.

```text
  +---------------------------------------------------------------+
  |  your app                                                     |
  |                                                               |
  |     state ------ view(&self) ------> Widget<Msg>             |
  |       ^                                    |                  |
  |       |  update(&mut self, msg)            |                  |
  +-------|------------------------------------|------------------+
          |                                    v
  +-------|------------------------------------|------------------+
  |  framework                                 |                  |
  |       |                          build tree, lay out (Taffy), |
  |   look up the handler            diff against the last tree   |
  |   of that widget -> Msg                    |                  |
  +-------^------------------------------------|------------------+
          |                                    v
  +-------|------------------------------------|------------------+
  |  native views (Android / iOS)              |                  |
  |   "widget 42 was clicked"        create / update / move /     |
  |                                  remove native views          |
  +---------------------------------------------------------------+
```

In words:

1. At startup the framework creates your app with the factory and calls `view`.
2. It turns the `Widget` into its own tree, gives every node a stable identifier, computes a
   frame for every node with Taffy, and creates the native views.
3. The user taps "+1". The native button reports "the widget with this identifier was clicked".
4. The framework finds that widget in the tree it built from your last `view`, takes the handler
   you attached with `on_click`, and gets `SampleMsg::Increment` from it.
5. It calls `update(SampleMsg::Increment)`, which `SampleApp` hands to `SampleState::update`. Your
   state changes.
6. It calls `view` again, builds a new tree, compares it with the previous one, and applies only
   the differences. Here that is one operation: change the text of one label.

Steps 4 to 6 are three lines in the shared session code:

```rust,ignore
/// Applies a message to the application and shows the result.
fn update(&mut self, cx: &mut P::Cx<'_>, message: Message) -> Result<(), P::Error> {
    self.apply(message);
    self.render_all(cx)
}
```

(from `rust/src/host/session.rs`)

Two design decisions are visible here.

**`view` always runs again after a message.** There is no "did anything change" flag for you to
return, and no way to forget to refresh. This keeps apps simple. The cost is paid inside the
engine: when the new tree is equal to the previous one, layout is skipped entirely, and when it
differs only the differing nodes produce native calls. So write `view` as if it were free, and do
not cache widgets.

**Handlers are read from the latest tree, never pushed to native views.** The native button only
knows its identifier. That is why two handlers compare equal whenever both are set
(`impl PartialEq for Handler` in `rust/src/message.rs`): a closure you re-create on every `view`
does not look like a change to the diff, and nothing has to be sent to the platform for it.

How the tree, the identifiers, the layout and the diff work is the subject of
[`../internals/`](../internals/). For writing apps, the loop above is all you need.

## Testing without a device

`SampleState::update` is an ordinary method on an ordinary struct. Nothing about it needs Android
or iOS, so the app's logic is tested with plain `cargo test`. `sample/state.rs` ends with a `tests`
module that holds one test. Make it look like this, with a second test that looks at the view:

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::SampleView;

    #[test]
    fn counting_and_resetting() {
        let mut state = SampleState::new();
        state.update(SampleMsg::Increment);
        state.update(SampleMsg::Increment);
        assert_eq!(state.count, 2);

        state.update(SampleMsg::Reset);
        assert_eq!(state.count, 0);
    }

    #[test]
    fn the_view_has_a_label_and_two_buttons() {
        let view = SampleView::render(&SampleState::new());
        // the scaffold's one child is its body, the column
        assert_eq!(view.children()[0].children().len(), 3);
    }
}
```

Run it from `notes/rust`:

```sh
cargo test
```

The first test drives the state exactly the way the framework does: it sends messages and looks
at the result. The test module is a child of the state's module, so it can read the private
`count` field directly. It needs no app and no view, which is the point of keeping the state on
its own. The second test renders the view for a state and inspects the description: the scaffold
has one child, its body, and the column in it has three. `children()` is a method of `RawWidget`, the untyped description a `Widget` dereferences to
(`rust/src/widget.rs`). Chapter 9 shows how to look deeper into a view.

This is the main practical benefit of the architecture: almost all of an app's behaviour is in
`update`, and `update` is testable in milliseconds. The real example apps do the same; see the
`tests` module at the bottom of `example-todo-minimal/rust/src/lib.rs`.

The framework itself also compiles on your machine. Its Android and iOS renderers are behind
`#[cfg(target_os = "android")]` and `#[cfg(target_os = "ios")]` in `rust/src/lib.rs`, so on a
desktop only the platform-independent parts are built, and that is all a test needs.

## The complete code so far

The three files, joined into one block. In the project each `// file:` comment starts a file of
its own, and `mod sample` is `sample/mod.rs`, which only declares `state` and `view` and re-exports
their types.

```rust
# mod theme {
#     use krabik_ui_dsl::ui::{Palette, Typography};
#     pub const LIGHT: Palette = Palette { primary: 0xFF63_66F1, ..Palette::LIGHT };
#     pub const DARK: Palette = Palette { primary: 0xFF4F_52DD, ..Palette::DARK };
#     pub const TYPOGRAPHY: Typography = Typography::MATERIAL;
# }
# mod sample {
# pub use state::{SampleMsg, SampleState};
# pub use view::SampleView;
# mod state {
// file: rust/src/sample/state.rs
use krabik_ui_dsl::command::Command;

/// Everything the user can do on the sample screen.
#[derive(Clone, Debug, PartialEq)]
pub enum SampleMsg {
    Increment,
    Reset,
}

/// The data the sample screen shows.
#[derive(Debug, Default)]
pub struct SampleState {
    count: i64,
}

impl SampleState {
    pub fn new() -> Self {
        Self::default()
    }

    /// The number the screen shows.
    pub fn count(&self) -> i64 {
        self.count
    }

    pub fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {
        match msg {
            SampleMsg::Increment => self.count += 1,
            SampleMsg::Reset => self.count = 0,
        }
        Command::none()
    }
}
# }
# mod view {

// file: rust/src/sample/view.rs
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{Button, Color, Column, Text, TextRole, Widget};
use krabik_ui_dsl::view;

use super::{SampleMsg, SampleState};

/// The sample screen's UI.
pub struct SampleView;

impl SampleView {
    pub fn render(state: &SampleState) -> Widget<SampleMsg> {
        view! {
            Scaffold(app_bar: AppBar::new("notes")) {
                Column(padding: 24, spacing: 12) {
                    Text(
                        format!("Count: {}", state.count()),
                        style: TextRole::HeadlineMedium,
                        color: Color::PRIMARY,
                    )
                    Button::filled("+1", on_click: SampleMsg::Increment)
                    Button::outlined("Reset", on_click: SampleMsg::Reset)
                }
            }
        }
    }
}
# }
# }

// file: rust/src/lib.rs, after `mod sample;` and `mod theme;`
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{Theme, ThemeMode, Widget};
use sample::{SampleMsg, SampleState, SampleView};

/// The app: it owns the state and hands messages and rendering to the
/// sample screen.
pub struct SampleApp {
    state: SampleState,
}

impl SampleApp {
    pub fn new() -> Self {
        Self { state: SampleState::new() }
    }

    /// Registers the app with the framework. The host calls this at startup.
    pub fn install() {
        set_app_factory(Self::new);
    }
}

impl Component for SampleApp {
    type Msg = SampleMsg;

    fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {
        self.state.update(msg)
    }

    fn view(&self) -> Widget<SampleMsg> {
        SampleView::render(&self.state)
    }
}

impl App for SampleApp {
    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }
}
```

plus the `tests` module shown above, at the end of `sample/state.rs`. In a project made by
`krabik create`, `lib.rs` also keeps its `impl Default`, the `hot_reload!` line and the two install
functions.

## Where this lives

- `rust/src/app.rs`: `Component`, `App`, `set_app_factory`, and `AnyApp`, the type-erased form
  the runtime holds.
- `rust/src/message.rs`: `Handler`, how a typed message is stored without the framework knowing
  its type.
- `rust/src/widget.rs`: `Widget<M>` and `RawWidget`.
- `rust/src/host/session.rs`: `Session::update` and `render_all`, the loop described above.
- `example-todo-minimal/rust/src/lib.rs`: a complete small app in one file.

Next: [2. Widgets and layout](02-widgets-and-layout.md).
