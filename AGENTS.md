# AGENTS.md

Guidance for coding agents working in this repository. Humans should start
with [README.md](README.md).

krabik builds cross-platform Rust mobile apps with native UI. It has three
packages:

| Package | What it is | Agent guide |
|---|---|---|
| `packages/krabik-cli` | The `krabik` CLI: create, build, run and watch Android and iOS apps; plugin tooling | this file |
| `packages/krabik-ui-dsl` | A UI framework: the whole app in Rust, drawn with native widgets, hot reload | [packages/krabik-ui-dsl/AGENTS.md](packages/krabik-ui-dsl/AGENTS.md) |
| `packages/krabik-router` | Typed routes for krabik-ui-dsl apps: `#[derive(Routes)]`, a `Router` with tabs, guards and deep links | its [README](packages/krabik-router/README.md) |

**Writing an app with krabik-ui-dsl** (not changing the framework)? Read
[packages/krabik-ui-dsl/docs/for-agents.md](packages/krabik-ui-dsl/docs/for-agents.md).

## Workspaces: always check which one you are in

There is more than one Cargo workspace. A plain `cargo` command at the root
only sees the root one.

- **Root workspace**: `krabik-cli` (default member, so `cargo run -- <args>`
  runs the CLI).
- **`packages/krabik-ui-dsl/rust`**: its own workspace (framework + macros)
  with its own `rust-toolchain.toml` that installs the Android and iOS targets.
- **Standalone crates**, each with an empty `[workspace]` table:
  `packages/krabik-ui-dsl/plugin-codegen`, `packages/krabik-ui-dsl/plugins/*`,
  `packages/krabik-ui-dsl/harness/rust`, `harness/plugins/krabik-echo`, and
  the `rust/` of `example`, `example-todo`, `example-todo-minimal`,
  `example-rop`, `example-mvvm`.
- **`packages/krabik-router`**: its own workspace (router + `macros`); its
  example app's `rust/` is a standalone crate.

Use `--manifest-path <crate>/Cargo.toml` for everything outside the root
workspace.

## Checks (what CI runs, `.github/workflows/ci.yml`)

```sh
# root workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# the DSL framework
cargo fmt --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --all --check
cargo clippy --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --workspace --all-targets --all-features -- -D warnings
cargo test --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --workspace --all-features

# each standalone crate you touched: fmt --check, clippy --all-targets -D warnings, test
cargo test --manifest-path packages/krabik-ui-dsl/example/rust/Cargo.toml

# the router
cargo fmt --manifest-path packages/krabik-router/Cargo.toml --all --check
cargo clippy --manifest-path packages/krabik-router/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path packages/krabik-router/Cargo.toml --workspace
cargo test --manifest-path packages/krabik-router/example/rust/Cargo.toml
```

Platform code compiles only for its target; a host build skips it. After
touching `rust/src/android` or `rust/src/ios` in the framework:

```sh
cargo clippy --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --target aarch64-linux-android -- -D warnings
cargo clippy --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --target aarch64-apple-ios-sim -- -D warnings
```

Run only the checks relevant to what you changed, but always the ones for
every crate you edited.

## Conventions

- Rust edition 2024, MSRV 1.99.1 (`rust-version` in the root `Cargo.toml`;
  CI tests on it, so do not use newer std APIs). Default rustfmt.
- Clippy warnings fail CI (`-D warnings`).
- `krabik-cli` forbids `unsafe` and warns on missing docs: every item,
  private ones included, gets a `///` comment.
- Comments and docs explain *why*, in full sentences. Keep the existing tone:
  plain English, short sentences.
- Docs live in `packages/*/docs/`, chapters numbered (`01-…md`), a
  `README.md` index per folder. Code blocks in docs that do not compile are
  marked ` ```rust,ignore `.
- Commits: short imperative subject (`add gestures`, `feat(dsl): …` in older
  history). Do not commit unless asked.

## The `krabik` CLI

| Command | Meaning |
|---|---|
| `doctor` | Check the development environment |
| `create [name] [--package] [--dsl-path]` | New krabik-ui-dsl app; in a terminal it asks for the name and package when they are left out |
| `toolchain` | Install the needed Rust targets |
| `devices [-a]`, `launch <emulator> <platform>` | List devices, boot an emulator or simulator |
| `run [device] [--platform] [--abi]` | Build, install and start; uses the only running device, or asks (a list of running ones, or of ones to boot) |
| `watch [device] [--platform]` | Hot reload the app (rebuild it without the `hot-reload` feature); picks the device like `run` |
| `plugin new <name> [--view]` | New plugin crate with Kotlin and Swift sides |
| `plugin generate [--check]` | Regenerate a plugin's Kotlin and Swift from its Rust API |
| `plugin sync` | Link an app's plugins into its Android and iOS projects |
| `clean [--purge]` | Remove build artifacts |

The DSL template lives in `packages/krabik-cli/src/dsl.rs`: generated files
are Rust string functions there, the Android boilerplate is copied from
`packages/krabik-ui-dsl/example-todo-minimal/android`. Tests:
`packages/krabik-cli/tests/create.rs`.

## Gotchas

- Adding a Swift file under `packages/krabik-ui-dsl/shared/ios` or an app's
  `ios/Sources` needs `xcodegen generate` in **every** app (`harness`,
  `example`, `example-todo`, `example-todo-minimal`, `example-rop`,
  `example-mvvm`, and `packages/krabik-router/example`): the committed `.xcodeproj` lists files
  one by one.
- `krabik run --platform ios` and `xcodegen generate` rewrite the committed
  `.xcodeproj` with new random ids. Restore it with `git checkout` unless the
  project really changed.
- After changing an app's plugin dependencies run `krabik plugin sync` in the
  app and commit the generated files; after changing a plugin's API run
  `krabik plugin generate` in the plugin (its tests fail when stale).
- Android builds of the DSL apps: `./gradlew :app:installDebug -PkrabikAbis=arm64-v8a`
  (pick the ABI of your emulator or device).
- UI suites (Espresso, XCUITest) are slow and timing-sensitive: run Android
  and iOS one after the other on a quiet machine, and compare a new failure
  against an untouched checkout before blaming the change.
- Adding a target to a `rust-toolchain.toml` makes rustup resync the
  `stable` toolchain.
