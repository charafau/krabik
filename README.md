<p align="center">
  <img src="assets/krabik.svg" alt="krabik logo" width="180">
</p>

<h1 align="center">krabik</h1>

<p align="center">
  <strong>Build cross-platform Rust mobile apps with native UI.</strong>
</p>

This repository is a Cargo workspace with the krabik toolchain and libraries:

| Package | Description |
| --- | --- |
| [`packages/krabik-cli`](packages/krabik-cli/) | The `krabik` CLI: scaffold, build, run, and watch krabik-ui-dsl apps on Android and iOS. |
| [`packages/krabik-ui-dsl`](packages/krabik-ui-dsl/) | A UI framework: the whole app is written in Rust and drawn with native Android and iOS widgets, with hot reload during development. |

## Quick start

```sh
cargo install --path packages/krabik-cli

krabik doctor          # check your development environment
krabik create my-app   # scaffold a new app in ./my-app (plain `krabik create` asks for the name)
cd my-app
krabik run             # build, install and launch the app
krabik watch           # put every change into the running app, state kept
```

The app is a [krabik-ui-dsl](packages/krabik-ui-dsl/) app: the whole app, UI
included, is written in Rust and drawn with native widgets.

See [`packages/krabik-cli/README.md`](packages/krabik-cli/README.md) for the full
command reference and platform requirements, and the
[krabik-ui-dsl tutorial](packages/krabik-ui-dsl/docs/tutorial/README.md) for
writing such an app.

## Development

Coding agents: see [AGENTS.md](AGENTS.md). Agents writing a krabik-ui-dsl app
should read [its guide](packages/krabik-ui-dsl/docs/for-agents.md), which
`krabik create` also copies into new projects.

```sh
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

`packages/krabik-cli` is the default workspace member, so `cargo run` at the
repository root runs the CLI:

```sh
cargo run -- create my-app
```

`packages/krabik-ui-dsl` is not part of the workspace; it has its own
workspace and toolchain file. Test it with:

```sh
cargo test --manifest-path packages/krabik-ui-dsl/rust/Cargo.toml --workspace --all-features
```
