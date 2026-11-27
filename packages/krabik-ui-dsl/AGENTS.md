# AGENTS.md: krabik-ui-dsl

Guidance for coding agents changing the framework or the apps in this
directory. Repository-wide rules (workspaces, CI checks, conventions) are in
the [root AGENTS.md](../../AGENTS.md).

**Writing app code** (an `update`, a `view`, a screen)? Read
[docs/for-agents.md](docs/for-agents.md) first; it is also what
`krabik create` puts into new projects as their `AGENTS.md`, so
keep it accurate when you change a public API.

## Where things are

| Path | What |
|---|---|
| `rust/` | The framework crate, its own Cargo workspace (with `rust/macros`, the `view!`, `#[derive(Widget)]` and `#[plugin]` macros) |
| `rust/src/app.rs`, `command.rs`, `navigation.rs`, `scaffold.rs`, `presentation.rs`, `style.rs` | The public app API: `Component`, `App`, `Command`, `Subscription`, chrome, colours |
| `rust/src/widgets/` | One file per widget; `mod.rs` has the `widgets!` table (unique tag per widget) |
| `rust/src/engine/` | Platform-independent core: tree, Taffy layout, measurement, diff to ops, `Runtime` |
| `rust/src/host/` | Session, events, list rows: what both platforms share |
| `rust/src/android/`, `rust/src/ios/` | The two renderers (JNI; objc2 UIKit). Only compiled for their target |
| `rust/src/plugin/` | Plugin runtime and transport |
| `shared/android`, `shared/ios` | Kotlin and Swift hosts every app links (`RustRootView`, `Krabik*` views) |
| `harness/` | Gallery the framework is developed and UI-tested against (plus the test plugin `harness/plugins/krabik-echo`) |
| `example/` | Showcase, one page per widget, with Espresso and XCUITest suites |
| `example-todo/`, `example-todo-minimal/` | Sample apps; the minimal one is the CLI's template |
| `plugins/` | First-party plugins (permissions, rating, video, webview) |
| `plugin-codegen/` | Generates a plugin's Kotlin and Swift from its Rust API |
| `docs/` | Tutorial, internals, platforms, design, recipes, reference |
| `TODO.md`, `MISSING.md` | Status and roadmap; known gaps. Update them when you close a gap |

Every app is `<app>/{rust,android,ios}`; its `rust/` is a standalone crate.

## Recipes: follow them, they list every file

- [Add a widget](docs/recipes/add-a-widget.md): about 20 files. In short:
  1. `rust/src/widgets/<w>.rs` (props with `#[derive(Widget)]`, an `about`
     text) and a row in the `widgets!` table in `widgets/mod.rs`; event types
     in `rust/src/host/events.rs`.
  2. Android: `rust/src/android/widgets/<w>.rs`, arms in
     `android/widgets/mod.rs`, `handles.rs`, `entry.rs`, and the Kotlin view in
     `shared/android/src/main/java/dev/krabik/ui/` plus `RustRootView.kt`.
  3. iOS: `rust/src/ios/widgets/<w>.rs`, arms in `ios/widgets/mod.rs`,
     `ios/host.rs`, `ios/events.rs`, and new `objc2-ui-kit` features in
     `rust/Cargo.toml`.
  4. Unit tests (`rust/src/ui.rs`, `engine/runtime.rs`), a showcase page
     (a new file in `example/rust/src/examples/`, wired in `examples/mod.rs`
     and listed in `catalog.rs`), UI tests in `ShowcaseTest.kt` and
     `ShowcaseUITests.swift`.
  5. A `## WidgetName` section in `docs/reference/<family>.md`.
     `rust/tests/reference_docs.rs` fails without it.
- [Add a chrome slot](docs/recipes/add-a-chrome-slot.md),
  [embed a native view](docs/recipes/embed-a-native-view.md),
  [write a plugin](docs/recipes/write-a-plugin.md),
  [write tests](docs/recipes/write-tests.md),
  [debug a render](docs/recipes/debug-a-render.md).

Before changing a design decision, read [docs/design/decisions.md](docs/design/decisions.md).

## Building and testing

```sh
# unit tests (host), from this directory
cargo test --manifest-path rust/Cargo.toml --workspace --all-features

# both renderers compile (a host build skips them)
cargo clippy --manifest-path rust/Cargo.toml --target aarch64-linux-android -- -D warnings
cargo clippy --manifest-path rust/Cargo.toml --target aarch64-apple-ios-sim -- -D warnings

# an app on Android (emulator running; pick its ABI)
cd example/android && ./gradlew :app:installDebug -PkrabikAbis=arm64-v8a
./gradlew :app:connectedDebugAndroidTest -PkrabikAbis=arm64-v8a   # Espresso; uninstalls the app after

# an app on iOS
cd example/ios && xcodebuild test -project KrabikUiDslExample.xcodeproj -scheme KrabikUiDslExample \
  -destination 'platform=iOS Simulator,name=iPhone 17'
```

- A single Espresso test: `-Pandroid.testInstrumentationRunnerArguments.class=pkg.Class#method`.
- A public API change usually breaks `example`, `example-todo`,
  `example-todo-minimal` and `harness`: run their `cargo test` /
  `cargo clippy --all-targets` too, and update `docs/for-agents.md`, the
  tutorial and the reference where they show the old API.
- A full iOS UI run takes about ten minutes, Android longer. Run them one
  after the other, never at the same time; compare failures against an
  untouched checkout (a `git worktree` of `HEAD`), some are known flaky.
- New Swift files need `xcodegen generate` in every app; restore unrelated
  `.xcodeproj` churn with `git checkout` (see the root AGENTS.md).
- Plugin values cross the bridge natively. The on-device check of every type
  is the harness's "Plugin bridge" page (`PluginBridgeTest`,
  `GalleryUITests/testPluginBridge`).
