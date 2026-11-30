//! The project template of a krabik-ui-dsl app.
//!
//! The framework is not published anywhere yet, so a project refers to a
//! local checkout of it by path: the Rust crate, the Kotlin and Swift hosts
//! and the build scripts all stay in the checkout. The project only holds the
//! app's crate and two thin platform shells.

use anyhow::{Context, Result, anyhow};

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::naming::ProjectName;
use crate::{run_command, theme};

/// The krabik-ui-dsl directory of the checkout this CLI was built from.
const DEFAULT_DSL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../krabik-ui-dsl");

/// The app of the framework whose Android shell is used as the template.
const TEMPLATE_APP: &str = "example-todo-minimal";

/// What a krabik-ui-dsl directory has to contain to create a project from it.
const REQUIRED: [&str; 5] = [
    "rust/Cargo.toml",
    "shared/android/rust.gradle.kts",
    "shared/ios/KrabikIOS.h",
    "shared/build-rust-ios.sh",
    "example-todo-minimal/android/gradlew",
];

/// The parts of the template's Android project that are the same in every
/// app: the Gradle wrapper and settings, the manifest and the resources.
///
/// The list is explicit, so that build directories and the template's own
/// sources and tests are never copied.
const ANDROID_BOILERPLATE: [&str; 8] = [
    "gradlew",
    "gradlew.bat",
    "gradle",
    "gradle.properties",
    "build.gradle.kts",
    ".gitignore",
    "app/src/main/AndroidManifest.xml",
    "app/src/main/res",
];

/// Characters that cannot be written into every file that names the
/// framework's directory: TOML, Kotlin, YAML, a shell script and a C header.
const UNSUPPORTED_PATH_CHARS: [char; 6] = ['"', '\\', '$', '`', '\n', '#'];

/// Finds the krabik-ui-dsl directory a project is created from.
///
/// `path` is the value of `--dsl-path`. Without it the checkout this CLI was
/// built from is used. The result is absolute, because it is written into
/// the project.
pub fn resolve_dsl_path(path: Option<&Path>) -> Result<String> {
    let given = path.is_some();
    let path = path.map_or_else(|| PathBuf::from(DEFAULT_DSL_PATH), Path::to_path_buf);

    let hint = if given {
        "check --dsl-path"
    } else {
        "pass the krabik-ui-dsl directory of a krabik checkout with --dsl-path"
    };

    let dsl = fs::canonicalize(&path)
        .map_err(|_| anyhow!("krabik-ui-dsl not found at {}; {hint}", path.display()))?;

    if let Some(missing) = REQUIRED.iter().find(|file| !dsl.join(file).exists()) {
        return Err(anyhow!(
            "{} is not a krabik-ui-dsl directory ({missing} is missing); {hint}",
            dsl.display()
        ));
    }

    let dsl = dsl
        .into_os_string()
        .into_string()
        .map_err(|path| anyhow!("the path {} is not valid UTF-8", path.to_string_lossy()))?;

    if let Some(bad) = dsl.chars().find(|c| UNSUPPORTED_PATH_CHARS.contains(c)) {
        return Err(anyhow!(
            "the path {dsl} contains {bad:?}, which a project cannot refer to; \
             move the krabik checkout"
        ));
    }

    Ok(dsl)
}

/// Creates the Rust, Android and iOS parts of a krabik-ui-dsl app in `root`.
///
/// `dsl` is the directory returned by [`resolve_dsl_path`].
pub fn create_dsl_project(
    name: &ProjectName,
    package_prefix: &str,
    root: &Path,
    dsl: &str,
) -> Result<()> {
    create_rust(name, package_prefix, root, dsl)?;
    create_android(name, package_prefix, root, dsl)?;
    // The app starts without plugins; `krabik plugin sync` rewrites these
    // files when it gains some. They exist from the start because the Gradle
    // settings and project.yml include them.
    fs::create_dir_all(root.join("ios"))?;
    let linked = crate::plugin::link(root, &[], Some(&name.swift_type_name()));
    for (path, content) in &linked.files {
        write(&root.join(path), content)?;
    }
    create_ios(name, package_prefix, root, dsl)?;
    create_agent_guide(name, package_prefix, root, dsl)?;
    Ok(())
}

/// The framework's guide for coding agents, relative to the krabik-ui-dsl
/// directory.
const AGENT_GUIDE: &str = "docs/for-agents.md";

/// Writes `AGENTS.md`, which coding agents read before changing the project,
/// and a `CLAUDE.md` that includes it for Claude Code.
///
/// The guide is read from the checkout like the Android boilerplate, so it
/// matches the framework the project uses. It is optional: an older checkout
/// without it still gets the project-specific part.
fn create_agent_guide(
    name: &ProjectName,
    package_prefix: &str,
    root: &Path,
    dsl: &str,
) -> Result<()> {
    let guide = fs::read_to_string(Path::new(dsl).join(AGENT_GUIDE)).ok();
    write(
        &root.join("AGENTS.md"),
        &agents_md(name, package_prefix, dsl, guide.as_deref()),
    )?;
    write(&root.join("CLAUDE.md"), "@AGENTS.md\n")
}

/// The project's `AGENTS.md`: what is specific to this project, followed by
/// the framework's `guide` with its links made absolute, because the docs
/// stay in the checkout.
fn agents_md(name: &ProjectName, package_prefix: &str, dsl: &str, guide: Option<&str>) -> String {
    let install = install_function(name);
    let jni_install = format!(
        "{}_AppBridge_install",
        name.jni_symbol_prefix(package_prefix)
    );
    let package = name.package_name();
    let scheme = url_scheme(name);

    let mut text = format!(
        r#"# AGENTS.md

`{package}` is a krabik-ui-dsl app: the UI is written in Rust and drawn with
native Android and iOS widgets.

- `rust/`: the app crate, where all app code goes. `rust/src/lib.rs` only
  wires the app together (`SampleApp`, the entry points). Each screen is a
  module with its state and its view in separate files: `rust/src/sample/state.rs`
  (`SampleState`, the `SampleMsg` messages and `update`, no widgets) and
  `rust/src/sample/view.rs` (`SampleView`, which only reads the state). Add
  screens the same way, and rename `sample` once the app has a real purpose.
- The colors are the `LIGHT` and `DARK` palettes in `rust/src/theme.rs`.
  `App::theme` in `lib.rs` puts them in a `Theme` with a `ThemeMode`
  (`System`, `Light`, `Dark`); the framework's default colors and the native
  chrome follow it. Use its roles by name (`Color::PRIMARY`) rather than
  fixed values. The same palette is in
  `android/app/src/main/res/values/colors.xml` with the themes in `values/`
  and `values-night/` (Android, for what shows before Rust and for dialogs)
  and `ios/Sources/Assets.xcassets` (the iOS accent color): change them
  together.
- `TYPOGRAPHY` in `rust/src/theme.rs` is the type scale: give texts a role
  (`Text::new(..).style(TextRole::TitleLarge)`) rather than a size.
- Deep links: `{scheme}://…` opens the app (the intent filter in
  `android/app/src/main/AndroidManifest.xml`, `CFBundleURLTypes` in
  `ios/project.yml`), and `App::open_url` turns the URL into a message. For
  typed routes, tabs and guards, use the `krabik-router` crate in
  `{dsl}/../krabik-router`.
- `android/`, `ios/`: thin platform shells. Leave them alone unless a task is
  about the platform project itself.
- The framework is the local checkout at `{dsl}`; its documentation is in
  `{dsl}/docs`.

Keep the entry points in `rust/src/lib.rs` under these names, the shells call
them: `{install}` (iOS), `{jni_install}` (Android), and the
`krabik_ui_dsl::hot_reload!` line.

## Commands

```sh
krabik run                    # build, install and start on Android
krabik run --platform ios     # the same on the iOS simulator
krabik watch                  # hot reload, keeps state (add --platform ios)
krabik plugin sync            # after changing plugin dependencies
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```
"#
    );

    if let Some(guide) = guide {
        let docs = format!("]({dsl}/docs/");
        let checkout = format!("]({dsl}/");
        text.push('\n');
        text.push_str(&guide.replace("](./", &docs).replace("](../", &checkout));
    } else {
        text.push_str(&format!(
            "\nHow to write the app: `{dsl}/docs/tutorial/README.md` and the widget reference in `{dsl}/docs/reference`.\n"
        ));
    }
    text
}

/// Writes a file, creating the directories above it.
fn write(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("failed to write {}", path.display()))
}

/// Copies a file or a directory with everything in it.
fn copy_recursively(from: &Path, to: &Path) -> Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to).with_context(|| format!("failed to create {}", to.display()))?;
        let entries =
            fs::read_dir(from).with_context(|| format!("failed to read {}", from.display()))?;
        for entry in entries {
            let entry = entry.with_context(|| format!("failed to read {}", from.display()))?;
            copy_recursively(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }

    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    // this keeps the permissions, `gradlew` has to stay executable
    fs::copy(from, to)
        .with_context(|| format!("failed to copy {} to {}", from.display(), to.display()))?;
    Ok(())
}

/// Creates the app's crate.
fn create_rust(name: &ProjectName, package_prefix: &str, root: &Path, dsl: &str) -> Result<()> {
    let rust_dir = root.join("rust");

    write(
        &rust_dir.join("Cargo.toml"),
        &cargo_toml(name.package_name(), dsl),
    )?;
    write(&rust_dir.join("src/lib.rs"), &lib_rs(name, package_prefix))?;
    write(&rust_dir.join("src/sample/mod.rs"), SAMPLE_MOD_RS)?;
    write(&rust_dir.join("src/sample/state.rs"), SAMPLE_STATE_RS)?;
    write(&rust_dir.join("src/sample/view.rs"), &sample_view_rs(name))?;
    write(&rust_dir.join("src/theme.rs"), &theme::theme_rs())?;
    write(&rust_dir.join(".gitignore"), "/target\n")?;

    Ok(())
}

/// The manifest of the app's crate.
fn cargo_toml(package_name: &str, dsl: &str) -> String {
    format!(
        r#"[package]
name = "{package_name}"
version = "0.1.0"
edition = "2024"

[lib]
# The staticlib is linked into the iOS app, the cdylib is loaded by the
# Android app.
crate-type = ["staticlib", "cdylib"]

[dependencies]
# The framework is used from a local krabik checkout. `hot-reload` lets
# `krabik watch` put new code into the running app during development.
krabik-ui-dsl = {{ path = "{dsl}/rust", features = ["hot-reload"] }}
jni = "0.22"

# The crate is a project of its own. The empty table keeps cargo from
# adopting a workspace in a directory above.
[workspace]
"#
    )
}

/// The app's entry point: `SampleApp` wires the sample screen's state and
/// view together, and the two functions the hosts call install it.
///
/// It holds no logic and draws nothing itself, so a new user sees where each
/// part of a screen goes: the state in `sample/state.rs`, the view in
/// `sample/view.rs`.
fn lib_rs(name: &ProjectName, package_prefix: &str) -> String {
    let install = install_function(name);
    let jni_install = format!(
        "{}_AppBridge_install",
        name.jni_symbol_prefix(package_prefix)
    );

    format!(
        r#"//! The app. `krabik run` builds and starts it, `krabik watch` puts every
//! change into the running app.
//!
//! This file only wires things together. The screen lives in `sample/`: its
//! state and messages in `sample/state.rs`, its view in `sample/view.rs`.

mod sample;
mod theme;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_ui_dsl::app::{{App, Component, set_app_factory}};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{{Theme, ThemeMode, Widget}};
use sample::{{SampleMsg, SampleState, SampleView}};

/// The app: it owns the state and hands messages and rendering to the
/// sample screen.
pub struct SampleApp {{
    state: SampleState,
}}

impl SampleApp {{
    pub fn new() -> Self {{
        Self {{
            state: SampleState::new(),
        }}
    }}

    /// Registers the app with the framework. The hosts call this at startup.
    pub fn install() {{
        set_app_factory(Self::new);
    }}
}}

impl Default for SampleApp {{
    fn default() -> Self {{
        Self::new()
    }}
}}

impl Component for SampleApp {{
    type Msg = SampleMsg;

    fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {{
        self.state.update(msg)
    }}

    fn view(&self) -> Widget<SampleMsg> {{
        SampleView::render(&self.state)
    }}
}}

impl App for SampleApp {{
    /// The app's light and dark palettes and its type scale, from
    /// `theme.rs`, and which palette to show: `ThemeMode::System` follows
    /// the device, `ThemeMode::Light` and `ThemeMode::Dark` always show one.
    /// Keep the mode in the state to let the user choose it.
    fn theme(&self) -> Theme {{
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }}
}}

// Lets `krabik watch` hand a rebuilt library to the running app. The state
// is kept as long as the layout of `SampleApp`, `SampleState` and
// `SampleMsg` stays the same.
krabik_ui_dsl::hot_reload!(SampleApp);

/// Called by the iOS host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "C" fn {install}() {{
    SampleApp::install();
}}

/// Called by the Android host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "system" fn {jni_install}<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {{
    SampleApp::install();
}}
"#
    )
}

/// The sample screen's module: it only names its two halves, so the state
/// and the view stay in files of their own.
const SAMPLE_MOD_RS: &str = r#"//! The sample screen: its state in `state.rs`, its view in `view.rs`.
//! Add more screens the same way, one module each.

mod state;
mod view;

pub use state::{SampleMsg, SampleState};
pub use view::SampleView;
"#;

/// The sample screen's state, its messages and how a message changes the
/// state. It uses no widgets, so it is tested with plain `cargo test`.
const SAMPLE_STATE_RS: &str = r#"//! What the sample screen knows, and how messages change it. Nothing here
//! draws anything: the view in `view.rs` reads this state.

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

    /// Applies a message to the state. The framework renders the view again
    /// afterwards. Slow work goes into the returned `Command`.
    pub fn update(&mut self, msg: SampleMsg) -> Command<SampleMsg> {
        match msg {
            SampleMsg::Increment => self.count += 1,
            SampleMsg::Reset => self.count = 0,
        }
        Command::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_and_resets() {
        let mut state = SampleState::new();
        let _ = state.update(SampleMsg::Increment);
        let _ = state.update(SampleMsg::Increment);
        assert_eq!(state.count(), 2);

        let _ = state.update(SampleMsg::Reset);
        assert_eq!(state.count(), 0);
    }
}
"#;

/// The sample screen's view: a scaffold with the project's name in the app
/// bar, the state's number and two buttons.
fn sample_view_rs(name: &ProjectName) -> String {
    // the launcher label of the Android app, see `strings_xml`; a project
    // name has no character a Rust string literal would need escaped
    let title = name.dir_name();

    format!(
        r#"//! How the sample screen looks. The view only reads the state; a button
//! sends a message, and `SampleState::update` in `state.rs` handles it.

use krabik_ui_dsl::scaffold::{{AppBar, Scaffold}};
use krabik_ui_dsl::ui::{{Button, Color, Column, Text, TextRole, Widget}};
use krabik_ui_dsl::view;

use super::{{SampleMsg, SampleState}};

/// The sample screen's UI.
pub struct SampleView;

impl SampleView {{
    /// Describes the screen for `state`. It runs again after every message.
    pub fn render(state: &SampleState) -> Widget<SampleMsg> {{
        // `view!` writes the tree as it nests: a node's settings go in its
        // parentheses (`padding: 24` calls `.padding(24)`) and its children
        // in its braces. It expands to the builder calls, so
        // `Column::new().padding(24).child(...)` works too.
        view! {{
            // The scaffold is the screen: the platform draws its app bar, and
            // the column is its body. It also has slots for a floating action
            // button, a drawer, a bottom navigation bar and a snackbar.
            Scaffold(app_bar: AppBar::new("{title}")) {{
                // Every color and text style here comes from the theme
                // `App::theme` returns: the page, the text and the buttons.
                // `Color::PRIMARY` and `TextRole::HeadlineMedium` name roles
                // of the theme; the color comes from the light or the dark
                // palette, whichever is on screen.
                Column(padding: 24, spacing: 12) {{
                    Text(
                        format!("Count: {{}}", state.count()),
                        style: TextRole::HeadlineMedium,
                        color: Color::PRIMARY,
                    )
                    Button::filled("+1", on_click: SampleMsg::Increment)
                    Button::outlined("Reset", on_click: SampleMsg::Reset)
                }}
            }}
        }}
    }}
}}
"#
    )
}

/// The name of the C function that installs the app, e.g. `my_app_install`.
fn install_function(name: &ProjectName) -> String {
    format!("{}_install", name.identifier())
}

/// The custom URL scheme the app is opened with, e.g. `myapp://notes/2`:
/// the package name in lower case without the characters a scheme may not
/// have. A scheme starts with a letter.
pub(crate) fn url_scheme(name: &ProjectName) -> String {
    let scheme: String = name
        .package_name()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        .collect();
    if scheme.starts_with(|c: char| c.is_ascii_alphabetic()) {
        scheme
    } else {
        format!("app{scheme}")
    }
}

/// The intent filter that opens the app for `scheme://` links.
fn deep_link_filter(scheme: &str) -> String {
    format!(
        r#"            <!-- Deep links: {scheme}://… opens the app, and App::open_url hears the URL. -->
            <intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="{scheme}" />
            </intent-filter>
"#
    )
}

/// Creates the Android shell.
fn create_android(name: &ProjectName, package_prefix: &str, root: &Path, dsl: &str) -> Result<()> {
    let android_dir = root.join("android");
    let template = Path::new(dsl).join(TEMPLATE_APP).join("android");

    for part in ANDROID_BOILERPLATE {
        copy_recursively(&template.join(part), &android_dir.join(part))?;
    }

    let package = name.java_package(package_prefix);
    let sources = android_dir
        .join("app/src/main/java")
        .join(name.java_package_path(package_prefix));

    write(
        &android_dir.join("settings.gradle.kts"),
        &settings_gradle(name.dir_name(), dsl),
    )?;
    write(
        &android_dir.join("app/build.gradle.kts"),
        &app_build_gradle(&package),
    )?;
    write(
        &android_dir.join("app/src/main/res/values/strings.xml"),
        &strings_xml(name.dir_name()),
    )?;
    // The theme replaces the template's: light in values/, dark in
    // values-night/, both from the palette in `theme.rs`.
    let res = android_dir.join("app/src/main/res");
    write(&res.join("values/colors.xml"), &theme::colors_xml())?;
    write(&res.join("values/themes.xml"), &theme::themes_xml(false))?;
    write(
        &res.join("values-night/themes.xml"),
        &theme::themes_xml(true),
    )?;
    write(
        &sources.join("MainActivity.kt"),
        &main_activity(&package, name.identifier()),
    )?;
    write(&sources.join("AppBridge.kt"), &app_bridge(&package))?;

    // The copied manifest learns the app's URL scheme.
    let manifest_path = android_dir.join("app/src/main/AndroidManifest.xml");
    let manifest = fs::read_to_string(&manifest_path)
        .with_context(|| format!("reading {}", manifest_path.display()))?;
    let end = "        </activity>";
    if !manifest.contains(end) {
        return Err(anyhow!(
            "{} has no activity to add the URL scheme to",
            manifest_path.display()
        ));
    }
    let manifest = manifest
        .replacen(
            end,
            &format!("{}{end}", deep_link_filter(&url_scheme(name))),
            1,
        )
        // A link must reach the running app through `onNewIntent`. Without
        // this Android starts a second activity, with a new app, for it.
        .replacen(
            "android:exported=\"true\"",
            "android:exported=\"true\"\n            android:launchMode=\"singleTask\"",
            1,
        );
    write(&manifest_path, &manifest)?;

    Ok(())
}

/// The Gradle settings: the app, and the framework's library as a module.
fn settings_gradle(project: &str, dsl: &str) -> String {
    format!(
        r#"pluginManagement {{
  repositories {{
    google {{
      content {{
        includeGroupByRegex("androidx.*")
        includeGroupByRegex("com\\.android.*")
        includeGroupByRegex("com\\.google.*")
      }}
    }}
    mavenCentral()
    gradlePluginPortal()
  }}
}}

dependencyResolutionManagement {{
  repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
  repositories {{
    google {{
      content {{
        includeGroupByRegex("androidx.*")
        includeGroupByRegex("com\\.android.*")
        includeGroupByRegex("com\\.google.*")
      }}
    }}
    mavenCentral()
  }}
}}

plugins {{
  id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}}

rootProject.name = "{project}"

include(":app")

// The framework's Android library, in a local krabik checkout.
include(":krabik-ui")
project(":krabik-ui").projectDir = file("{dsl}/shared/android")

// The plugins the Rust crate depends on, linked by `krabik plugin sync`.
apply(from = "krabik-plugins.settings.gradle.kts")
"#
    )
}

/// The Gradle build of the app module.
fn app_build_gradle(package: &str) -> String {
    format!(
        r#"plugins {{
  alias(libs.plugins.android.application)
}}

android {{
  namespace = "{package}"
  compileSdk = 37

  defaultConfig {{
    applicationId = "{package}"
    minSdk = 24
    targetSdk = 37
    versionCode = 1
    versionName = "1.0"
  }}

  buildTypes {{
    release {{
      isMinifyEnabled = false
    }}
  }}
  compileOptions {{
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
  }}
}}

kotlin {{
  jvmToolchain(17)
}}

dependencies {{
  // The framework's Android half.
  implementation(project(":krabik-ui"))
  // The plugins the Rust crate depends on; see krabik-plugins.settings.gradle.kts.
  implementation(project(":krabik-plugins"))
}}

// Builds ../rust for Android and packages the library with the app.
extra["krabikMinSdk"] = android.defaultConfig.minSdk
apply(from = project(":krabik-ui").projectDir.resolve("rust.gradle.kts"))
"#
    )
}

/// The string resources: the name of the app.
fn strings_xml(app_name: &str) -> String {
    format!("<resources>\n    <string name=\"app_name\">{app_name}</string>\n</resources>\n")
}

/// The activity: it loads the app's library and installs the app.
fn main_activity(package: &str, lib_name: &str) -> String {
    format!(
        r#"package {package}

import dev.krabik.ui.KrabikActivity

/** Loads the app's library, which includes the framework, and installs the app. */
class MainActivity : KrabikActivity() {{
    override fun loadNativeLibrary() {{
        System.loadLibrary("{lib_name}")
    }}

    override fun installApp() {{
        AppBridge.install()
    }}
}}
"#
    )
}

/// The Kotlin side of the JNI function that installs the app.
fn app_bridge(package: &str) -> String {
    format!(
        r#"package {package}

/** Installs the app. [MainActivity] calls this once the library is loaded. */
object AppBridge {{
    /** Registers the app with the framework; implemented in `rust/src/lib.rs`. */
    external fun install()
}}
"#
    )
}

/// Creates the iOS shell and generates its Xcode project.
fn create_ios(name: &ProjectName, package_prefix: &str, root: &Path, dsl: &str) -> Result<()> {
    let ios_dir = root.join("ios");
    let app = name.swift_type_name();
    let install = install_function(name);

    write(
        &ios_dir.join("project.yml"),
        &project_yml(
            &app,
            name.identifier(),
            package_prefix,
            &name.bundle_id(package_prefix),
            &url_scheme(name),
            dsl,
        ),
    )?;
    write(&ios_dir.join("Signing.xcconfig"), SIGNING_XCCONFIG)?;
    write(
        &ios_dir.join("Sources/Bridging.h"),
        &bridging_header(&install, dsl),
    )?;
    write(
        &ios_dir.join("Sources").join(format!("{app}App.swift")),
        &app_swift(&app, &install),
    )?;
    write(&ios_dir.join(".gitignore"), IOS_GITIGNORE)?;
    // The accent color tints the native controls; project.yml names it.
    let assets = ios_dir.join("Sources/Assets.xcassets");
    write(&assets.join("Contents.json"), theme::ASSETS_CONTENTS_JSON)?;
    write(
        &assets.join("AccentColor.colorset/Contents.json"),
        &theme::accent_colorset_json(),
    )?;

    let mut cmd = Command::new("xcodegen");
    cmd.arg("generate").current_dir(&ios_dir);
    run_command(&mut cmd, "xcodegen generate")
}

/// The Xcode project is regenerated by `xcodegen`, the rest is local.
const IOS_GITIGNORE: &str = "build/\nDerivedData/\n*.xcodeproj\nLocal.xcconfig\n.DS_Store\n";

const SIGNING_XCCONFIG: &str = r#"// Signing settings for this app. Create `Local.xcconfig` next to this file
// with `DEVELOPMENT_TEAM = <your team id>` to build for a device; it is
// ignored by git.
#include? "Local.xcconfig"
"#;

/// The XcodeGen specification of the app.
///
/// The first `name:` and the first `PRODUCT_BUNDLE_IDENTIFIER:` are read by
/// `run` and `watch`.
fn project_yml(
    app: &str,
    lib_name: &str,
    package_prefix: &str,
    bundle_id: &str,
    scheme: &str,
    dsl: &str,
) -> String {
    format!(
        r#"# The Xcode project is generated from this file: `krabik run --platform ios`
# does that, or run `xcodegen generate` here.
name: {app}
# The plugins the Rust crate depends on, linked by `krabik plugin sync`.
include:
  - krabik-plugins.yml
options:
  bundleIdPrefix: {package_prefix}
  deploymentTarget:
    iOS: "16.0"
  createIntermediateGroups: true

# `Local.xcconfig` is optional: put DEVELOPMENT_TEAM = <your team id> there to
# run on a device. The simulator needs no signing identity.
configFiles:
  Debug: Signing.xcconfig
  Release: Signing.xcconfig
settings:
  base:
    SWIFT_VERSION: "5.9"
    GENERATE_INFOPLIST_FILE: YES
    CODE_SIGN_STYLE: Automatic
    INFOPLIST_KEY_UILaunchScreen_Generation: YES
    INFOPLIST_KEY_UIApplicationSceneManifest_Generation: YES
    # The Rust build phase runs cargo, which reads and writes outside the
    # script's declared inputs.
    ENABLE_USER_SCRIPT_SANDBOXING: NO

targets:
  {app}:
    type: application
    platform: iOS
    # XcodeGen writes this file; the keys Xcode generates are added to it.
    info:
      path: Sources/Info.plist
      properties:
        # Deep links: {scheme}://… opens the app, and App::open_url hears the URL.
        CFBundleURLTypes:
          - CFBundleURLName: {bundle_id}
            CFBundleURLSchemes: [{scheme}]
    sources:
      - path: Sources
      # The framework's Swift host, in a local krabik checkout.
      - path: "{dsl}/shared/ios"
    preBuildScripts:
      # Builds ../rust so the app never links a stale library.
      - name: Build Rust library
        basedOnDependencyAnalysis: false
        script: |
          "{dsl}/shared/build-rust-ios.sh"
    settings:
      base:
        PRODUCT_BUNDLE_IDENTIFIER: {bundle_id}
        PRODUCT_NAME: {app}
        # The app's primary color, light and dark, from Sources/Assets.xcassets.
        ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME: AccentColor
        # The catalog has no app icon yet; add an AppIcon set and name it here.
        ASSETCATALOG_COMPILER_APPICON_NAME: ""
        RUST_LIB: {lib_name}
        SWIFT_OBJC_BRIDGING_HEADER: Sources/Bridging.h
        LIBRARY_SEARCH_PATHS:
          - $(SRCROOT)/../rust/target/xcode/$(PLATFORM_NAME)-$(CONFIGURATION)
        OTHER_LDFLAGS:
          - -l$(RUST_LIB)
"#
    )
}

/// The header that shows the framework's C interface and the app's install
/// function to Swift.
fn bridging_header(install: &str, dsl: &str) -> String {
    format!(
        r#"// Exposes the framework's C interface and this app's install function to Swift.

#include "{dsl}/shared/ios/KrabikIOS.h"

/// Registers the app with the framework. Call once at startup, before any
/// root view is created. Implemented in `rust/src/lib.rs`.
void {install}(void);
"#
    )
}

/// The SwiftUI entry point. `ContentView` is part of the framework's host.
fn app_swift(app: &str, install: &str) -> String {
    format!(
        r#"import SwiftUI

@main
struct {app}App: App {{
    init() {{
        // Registers the app with the framework before any view is created.
        {install}()
    }}

    var body: some Scene {{
        WindowGroup {{
            ContentView()
                // Deep links: plugins get them first, then App::open_url.
                .onOpenURL {{ url in KrabikPlugins.open(url) }}
        }}
    }}
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust;

    const DSL: &str = "/work/krabik/packages/krabik-ui-dsl";

    #[test]
    fn test_cargo_toml_depends_on_the_framework_with_hot_reload() {
        let toml = cargo_toml("my-app", DSL);
        assert!(toml.contains("name = \"my-app\""), "{toml}");
        assert!(toml.contains("crate-type = [\"staticlib\", \"cdylib\"]"));

        // `run` and `watch` recognise the project by this dependency
        let dependency = rust::dsl_dependency(&toml).expect("the dependency is declared");
        assert!(dependency.contains("/work/krabik/packages/krabik-ui-dsl/rust"));
        assert!(crate::hot::is_hot_reload_project(&toml));
    }

    #[test]
    fn test_lib_rs_exports_the_install_functions() {
        let name = ProjectName::parse("my-app").unwrap();
        let lib = lib_rs(&name, "com.example");

        assert!(
            lib.contains("pub extern \"C\" fn my_app_install()"),
            "{lib}"
        );
        assert!(
            lib.contains(
                "pub extern \"system\" fn Java_com_example_my_1app_AppBridge_install<'caller>("
            ),
            "{lib}"
        );
        assert!(lib.contains("krabik_ui_dsl::hot_reload!(SampleApp);"));
        assert!(lib.contains("mod sample;"));
        // the braces of the template are not left doubled
        assert!(!lib.contains("{{"), "{lib}");
    }

    #[test]
    fn test_sample_screen_keeps_state_and_view_apart() {
        let name = ProjectName::parse("my-app").unwrap();
        let view = sample_view_rs(&name);

        assert!(view.contains("AppBar::new(\"my-app\")"), "{view}");
        assert!(view.contains("pub struct SampleView;"), "{view}");
        assert!(!view.contains("{{"), "{view}");

        // the state is plain data and logic, it draws nothing
        assert!(SAMPLE_STATE_RS.contains("pub struct SampleState"));
        assert!(!SAMPLE_STATE_RS.contains("krabik_ui_dsl::ui"));
    }

    #[test]
    fn test_agents_md_names_the_project_and_makes_the_guide_links_absolute() {
        let name = ProjectName::parse("my-app").unwrap();
        let guide = "# Guide\n\n[tutorial](./tutorial/README.md), [gaps](../MISSING.md)\n";
        let text = agents_md(&name, "com.example", DSL, Some(guide));

        assert!(text.contains("`my-app` is a krabik-ui-dsl app"), "{text}");
        assert!(text.contains("`my_app_install`"), "{text}");
        assert!(
            text.contains("`Java_com_example_my_1app_AppBridge_install`"),
            "{text}"
        );
        assert!(
            text.contains(
                "[tutorial](/work/krabik/packages/krabik-ui-dsl/docs/tutorial/README.md)"
            ),
            "{text}"
        );
        assert!(
            text.contains("[gaps](/work/krabik/packages/krabik-ui-dsl/MISSING.md)"),
            "{text}"
        );
        assert!(!text.contains("{{"), "{text}");
    }

    #[test]
    fn test_agents_md_without_a_guide_points_to_the_docs() {
        let name = ProjectName::parse("my-app").unwrap();
        let text = agents_md(&name, "com.example", DSL, None);

        assert!(text.contains("`my-app` is a krabik-ui-dsl app"), "{text}");
        assert!(
            text.contains("/work/krabik/packages/krabik-ui-dsl/docs/tutorial/README.md"),
            "{text}"
        );
    }

    #[test]
    fn test_android_files_agree_on_the_package() {
        let gradle = app_build_gradle("io.acme.my_app");
        assert!(gradle.contains("namespace = \"io.acme.my_app\""));
        assert!(gradle.contains("applicationId = \"io.acme.my_app\""));

        let activity = main_activity("io.acme.my_app", "my_app");
        assert!(activity.starts_with("package io.acme.my_app\n"));
        assert!(activity.contains("System.loadLibrary(\"my_app\")"));

        assert!(app_bridge("io.acme.my_app").starts_with("package io.acme.my_app\n"));
    }

    #[test]
    fn test_settings_gradle_includes_the_framework() {
        let settings = settings_gradle("my-app", DSL);
        assert!(settings.contains("rootProject.name = \"my-app\""));
        assert!(settings.contains(
            "project(\":krabik-ui\").projectDir = \
             file(\"/work/krabik/packages/krabik-ui-dsl/shared/android\")"
        ));
        // the backslashes of the regular expressions are kept
        assert!(settings.contains(r#"includeGroupByRegex("com\\.android.*")"#));
    }

    #[test]
    fn test_project_yml() {
        let yml = project_yml(
            "MyApp",
            "my_app",
            "com.example",
            "com.example.my-app",
            "my-app",
            DSL,
        );
        assert!(yml.contains("CFBundleURLSchemes: [my-app]"));
        assert!(yml.contains("\nname: MyApp\n"));
        assert!(yml.contains("PRODUCT_BUNDLE_IDENTIFIER: com.example.my-app"));
        assert!(yml.contains("RUST_LIB: my_app"));
        assert!(yml.contains("- path: \"/work/krabik/packages/krabik-ui-dsl/shared/ios\""));
        assert!(yml.contains("\"/work/krabik/packages/krabik-ui-dsl/shared/build-rust-ios.sh\""));
    }

    #[test]
    fn test_ios_sources_use_the_install_function() {
        let header = bridging_header("my_app_install", DSL);
        assert!(header.contains("void my_app_install(void);"));
        assert!(
            header.contains(
                "#include \"/work/krabik/packages/krabik-ui-dsl/shared/ios/KrabikIOS.h\""
            )
        );

        let swift = app_swift("MyApp", "my_app_install");
        assert!(swift.contains("struct MyAppApp: App {"));
        assert!(swift.contains("my_app_install()"));
    }

    #[test]
    fn test_resolve_dsl_path_defaults_to_the_checkout() {
        let dsl = resolve_dsl_path(None).unwrap();
        assert!(Path::new(&dsl).is_absolute());
        assert!(dsl.ends_with("krabik-ui-dsl"), "{dsl}");
    }

    #[test]
    fn test_resolve_dsl_path_rejects_other_directories() {
        let dir = std::env::temp_dir();
        let err = resolve_dsl_path(Some(&dir)).unwrap_err().to_string();
        assert!(err.contains("is not a krabik-ui-dsl directory"), "{err}");
        assert!(err.contains("--dsl-path"), "{err}");

        let err = resolve_dsl_path(Some(Path::new("/does/not/exist")))
            .unwrap_err()
            .to_string();
        assert!(err.contains("not found"), "{err}");
    }
}
