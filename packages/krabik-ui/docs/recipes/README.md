# Recipes

Task-oriented walkthroughs for changing the framework itself. Each one is a checklist you can
follow from top to bottom: the files to touch in order, code modelled on an existing case, what
the compiler reports at each step, how to verify the result, and a section on what the compiler
will not catch.

They assume you know the vocabulary. If a term is unfamiliar, the tutorial in
[`../tutorial/`](../tutorial/) introduces the public API, the chapters in
[`../internals/`](../internals/README.md) explain the engine (widgets, the tree, layout, the
diff, the session), and those in [`../platforms/`](../platforms/README.md) explain how Rust
reaches Android and iOS.

| Recipe | What it covers |
|---|---|
| [Add a widget](add-a-widget.md) | Adds a new leaf widget end to end, carrying an invented `Stepper` through the properties, the event path, Android (Rust and Kotlin), iOS, tests and the showcase. |
| [Add a chrome slot](add-a-chrome-slot.md) | Adds a piece of native chrome around a screen, following the floating action button for plain configuration and the snackbar for chrome the platform can dismiss on its own. |
| [Write tests](write-tests.md) | Shows how to test at each level, from an app's `update` to the engine, the session with its fake platform, the macros, Espresso and XCUITest, and how to run a single test. |
| [Write a plugin](write-a-plugin.md) | For plugin authors: a crate with a typed Rust API, generated Kotlin and Swift interfaces and their implementations, a call, a stream and a native view, linked into an app with `krabik plugin sync`. |
| [Embed a native view](embed-a-native-view.md) | For applications, not for changing the framework: placing a view made by the app's own Kotlin and Swift code (a map, a video player) in a Rust-described screen. |
| [Railway-oriented programming](railway-oriented-programming.md) | For applications: a use case that can fail in many ways as a railway of `Result`s, with pure steps in `update`, the rest in a `Command`, and the outcome rendered whatever track it is on. The app is [`example-rop`](../../example-rop/README.md). |
| [App architecture](app-architecture.md) | For applications: MVVM in krabik. Views, view models, repositories, data sources and a `reqwest` client on tokio, wired by constructor injection, with failures on a typed railway. The app is [`example-mvvm`](../../example-mvvm/README.md). |
| [Debug a render](debug-a-render.md) | Gives a stage-by-stage procedure for finding out why something on screen is wrong, and the causes that have occurred in this codebase. |

## Three commands worth memorising

The Android and iOS renderers are compiled only for their targets, so a change to shared code
needs all three before it is known to build:

```sh
cargo check --manifest-path rust/Cargo.toml
cargo check --manifest-path rust/Cargo.toml --target aarch64-linux-android
cargo check --manifest-path rust/Cargo.toml --target aarch64-apple-ios-sim
```

## Where to start

- Changing what a screen can contain: [Add a widget](add-a-widget.md).
- Changing what surrounds a screen: [Add a chrome slot](add-a-chrome-slot.md).
- Something looks wrong and you do not know where: [Debug a render](debug-a-render.md), then
  [Write tests](write-tests.md) to pin it down at the stage you found.
