//! End-to-end tests for the `create` command.
//!
//! The `xcodegen` executable is replaced by a small shell script and the
//! krabik-ui-dsl checkout by a fake one, so that the generated project can be
//! inspected without a full Android/Xcode toolchain being installed.

#![cfg(unix)]

mod common;

use common::{FakeToolchain, cli, fake_dsl};
use predicates::prelude::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// A toolchain with a fake `xcodegen` that records the directory it was run in.
fn dsl_toolchain() -> FakeToolchain {
    FakeToolchain::new(&[(
        "xcodegen",
        "#!/bin/sh\necho \"xcodegen $* in $(basename \"$PWD\")\" >> \"$FAKE_LOG\"\nexit 0\n",
    )])
}

/// Runs `create` with a fake krabik-ui-dsl directory and returns
/// the working directory, the project root and the framework's directory.
fn create_dsl(args: &[&str]) -> (TempDir, PathBuf, PathBuf) {
    let tools = dsl_toolchain();
    let work = TempDir::new().unwrap();
    // the path is written into the project in its canonical form
    let dsl = fs::canonicalize(fake_dsl(work.path())).unwrap();

    cli(&tools)
        .current_dir(work.path())
        .env("FAKE_LOG", work.path().join("calls.log"))
        .args(["create", args[0], "--dsl-path"])
        .arg(&dsl)
        .args(&args[1..])
        .assert()
        .success();

    let project = work.path().join(args[0]);
    (work, project, dsl)
}

#[test]
fn create_creates_an_app_crate_that_uses_the_framework() {
    let (_work, project, dsl) = create_dsl(&["my-app"]);

    let cargo_toml = fs::read_to_string(project.join("rust/Cargo.toml")).unwrap();
    assert!(cargo_toml.contains("name = \"my-app\""), "{cargo_toml}");
    assert!(
        cargo_toml.contains(&format!(
            "krabik-ui-dsl = {{ path = \"{}/rust\", features = [\"hot-reload\"] }}",
            dsl.display()
        )),
        "{cargo_toml}"
    );

    let lib = fs::read_to_string(project.join("rust/src/lib.rs")).unwrap();
    assert!(lib.contains("fn my_app_install()"), "{lib}");
    assert!(
        lib.contains("fn Java_com_example_my_1app_AppBridge_install"),
        "{lib}"
    );
    assert!(lib.contains("hot_reload!(SampleApp)"), "{lib}");
    assert!(lib.contains("mod sample;"), "{lib}");

    // the sample screen keeps its state and its view in separate files
    let state = fs::read_to_string(project.join("rust/src/sample/state.rs")).unwrap();
    assert!(state.contains("pub struct SampleState"), "{state}");
    assert!(state.contains("pub enum SampleMsg"), "{state}");
    let view = fs::read_to_string(project.join("rust/src/sample/view.rs")).unwrap();
    // the screen is a scaffold with a native app bar named after the
    // project, written with the `view!` macro
    assert!(view.contains("use krabik_ui_dsl::view;"), "{view}");
    assert!(view.contains("view! {"), "{view}");
    assert!(
        view.contains("Scaffold(app_bar: AppBar::new(\"my-app\"))"),
        "{view}"
    );

    // the framework's guide for coding agents, with links into the checkout
    let agents = fs::read_to_string(project.join("AGENTS.md")).unwrap();
    assert!(
        agents.contains("`my-app` is a krabik-ui-dsl app"),
        "{agents}"
    );
    assert!(
        agents.contains(&format!(
            "[the tutorial]({}/docs/tutorial/README.md)",
            dsl.display()
        )),
        "{agents}"
    );
    let claude = fs::read_to_string(project.join("CLAUDE.md")).unwrap();
    assert_eq!(claude, "@AGENTS.md\n");

    // the project declares the targets it needs, so it does not depend on
    // the machine being set up beforehand
    let toolchain = fs::read_to_string(project.join("rust-toolchain.toml")).unwrap();
    assert!(toolchain.contains("aarch64-linux-android"), "{toolchain}");
    assert!(toolchain.contains("aarch64-apple-ios-sim"), "{toolchain}");
}

#[test]
fn create_creates_an_android_shell_around_the_framework() {
    use std::os::unix::fs::PermissionsExt;

    let (_work, project, dsl) = create_dsl(&["my-app", "--package", "io.acme"]);
    let android = project.join("android");

    // the boilerplate comes from the template app of the framework
    for file in [
        "gradlew.bat",
        "gradle/libs.versions.toml",
        "gradle/wrapper/gradle-wrapper.properties",
        "gradle.properties",
        "build.gradle.kts",
        ".gitignore",
        "app/src/main/AndroidManifest.xml",
        "app/src/main/res/values/themes.xml",
    ] {
        assert!(android.join(file).is_file(), "missing {file}");
    }
    let gradlew = fs::metadata(android.join("gradlew")).unwrap();
    assert!(gradlew.permissions().mode() & 0o111 != 0, "not executable");

    // the template's own sources, tests and build output are left out
    assert!(!android.join("app/build").exists());
    assert!(!android.join("app/src/androidTest").exists());
    assert!(!android.join("app/src/main/java/com/example").exists());

    let settings = fs::read_to_string(android.join("settings.gradle.kts")).unwrap();
    assert!(
        settings.contains("rootProject.name = \"my-app\""),
        "{settings}"
    );
    assert!(
        settings.contains(&format!("file(\"{}/shared/android\")", dsl.display())),
        "{settings}"
    );

    let gradle = fs::read_to_string(android.join("app/build.gradle.kts")).unwrap();
    assert!(
        gradle.contains("namespace = \"io.acme.my_app\""),
        "{gradle}"
    );
    assert!(
        gradle.contains("applicationId = \"io.acme.my_app\""),
        "{gradle}"
    );

    let sources = android.join("app/src/main/java/io/acme/my_app");
    let activity = fs::read_to_string(sources.join("MainActivity.kt")).unwrap();
    assert!(
        activity.starts_with("package io.acme.my_app\n"),
        "{activity}"
    );
    assert!(
        activity.contains("System.loadLibrary(\"my_app\")"),
        "{activity}"
    );
    let bridge = fs::read_to_string(sources.join("AppBridge.kt")).unwrap();
    assert!(bridge.starts_with("package io.acme.my_app\n"), "{bridge}");

    // the JNI function is the one the bridge declares
    let lib = fs::read_to_string(project.join("rust/src/lib.rs")).unwrap();
    assert!(
        lib.contains("fn Java_io_acme_my_1app_AppBridge_install"),
        "{lib}"
    );

    // the name of the template app is replaced
    let strings = fs::read_to_string(android.join("app/src/main/res/values/strings.xml")).unwrap();
    assert!(strings.contains(">my-app<"), "{strings}");
}

#[test]
fn create_creates_an_ios_shell_around_the_framework() {
    let (work, project, dsl) = create_dsl(&["my-app", "--package", "io.acme"]);
    let ios = project.join("ios");

    let yml = fs::read_to_string(ios.join("project.yml")).unwrap();
    assert!(yml.contains("\nname: MyApp\n"), "{yml}");
    assert!(
        yml.contains("PRODUCT_BUNDLE_IDENTIFIER: io.acme.my-app"),
        "{yml}"
    );
    assert!(yml.contains("RUST_LIB: my_app"), "{yml}");
    // The plugin links exist from the start: project.yml includes them.
    assert!(yml.contains("include:\n  - krabik-plugins.yml"), "{yml}");
    let plugins = fs::read_to_string(ios.join("krabik-plugins.yml")).unwrap();
    assert!(plugins.contains("targets:\n  MyApp:"), "{plugins}");
    assert!(
        ios.join("KrabikPlugins/GeneratedPluginRegistrant.swift")
            .is_file()
    );
    assert!(
        project
            .join("android/krabik-plugins.settings.gradle.kts")
            .is_file()
    );
    assert!(
        yml.contains(&format!("- path: \"{}/shared/ios\"", dsl.display())),
        "{yml}"
    );
    assert!(
        yml.contains(&format!("\"{}/shared/build-rust-ios.sh\"", dsl.display())),
        "{yml}"
    );

    let header = fs::read_to_string(ios.join("Sources/Bridging.h")).unwrap();
    assert!(header.contains("void my_app_install(void);"), "{header}");
    let swift = fs::read_to_string(ios.join("Sources/MyAppApp.swift")).unwrap();
    assert!(swift.contains("my_app_install()"), "{swift}");
    assert!(ios.join("Signing.xcconfig").is_file());

    // the Xcode project is generated in the iOS directory
    let log = fs::read_to_string(work.path().join("calls.log")).unwrap();
    assert!(log.contains("xcodegen generate in ios"), "{log}");
}

#[test]
fn create_uses_the_checkout_of_the_cli_by_default() {
    let tools = dsl_toolchain();
    let work = TempDir::new().unwrap();

    cli(&tools)
        .current_dir(work.path())
        .env("FAKE_LOG", work.path().join("calls.log"))
        .args(["create", "demo"])
        .assert()
        .success();

    let project = work.path().join("demo");
    let cargo_toml = fs::read_to_string(project.join("rust/Cargo.toml")).unwrap();
    assert!(
        cargo_toml.contains("/packages/krabik-ui-dsl/rust\""),
        "{cargo_toml}"
    );

    // the real Gradle wrapper and launcher icons are copied
    assert!(
        project
            .join("android/gradle/wrapper/gradle-wrapper.jar")
            .is_file()
    );
    assert!(
        project
            .join("android/app/src/main/res/mipmap-hdpi/ic_launcher.webp")
            .is_file()
    );
    assert!(!project.join("android/app/src/androidTest").exists());
}

#[test]
fn create_fails_for_a_directory_that_is_not_the_framework() {
    let tools = dsl_toolchain();
    let work = TempDir::new().unwrap();
    let other = TempDir::new().unwrap();

    cli(&tools)
        .current_dir(work.path())
        .args(["create", "demo", "--dsl-path"])
        .arg(other.path())
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("is not a krabik-ui-dsl directory"))
        .stderr(predicate::str::contains("--dsl-path"));

    // nothing is left behind, not even the staging directory
    let leftovers: Vec<_> = fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(leftovers.is_empty(), "left over: {leftovers:?}");
}

#[test]
fn create_inside_a_workspace_does_not_register_the_project() {
    let tools = dsl_toolchain();
    let work = TempDir::new().unwrap();
    let dsl = fake_dsl(work.path());
    let manifest = work.path().join("Cargo.toml");
    let original = "[workspace]\nmembers = []\nresolver = \"2\"\n";
    fs::write(&manifest, original).unwrap();

    cli(&tools)
        .current_dir(work.path())
        .env("FAKE_LOG", work.path().join("calls.log"))
        .args(["create", "my-app", "--dsl-path"])
        .arg(&dsl)
        .assert()
        .success();

    // the generated crate is standalone, but the enclosing workspace is untouched
    assert!(work.path().join("my-app/rust/Cargo.toml").is_file());
    assert_eq!(fs::read_to_string(&manifest).unwrap(), original);
}

/// A toolchain whose `xcodegen` fails, so that `create` fails late, after
/// most of the project was written.
fn failing_toolchain() -> FakeToolchain {
    FakeToolchain::new(&[(
        "xcodegen",
        "#!/bin/sh\necho 'xcodegen failed' >&2\nexit 1\n",
    )])
}

#[test]
fn a_failed_create_leaves_nothing_behind() {
    let tools = failing_toolchain();
    let work = TempDir::new().unwrap();
    let parent = TempDir::new().unwrap();
    let dsl = fake_dsl(parent.path());

    cli(&tools)
        .current_dir(work.path())
        .args(["create", "my-app", "--dsl-path"])
        .arg(&dsl)
        .assert()
        .failure()
        .code(1);

    // neither the project nor the staging directory may be left over
    let leftovers: Vec<_> = fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(leftovers.is_empty(), "left over: {leftovers:?}");
}

#[test]
fn a_failed_create_can_be_retried() {
    let tools = failing_toolchain();
    let work = TempDir::new().unwrap();
    let parent = TempDir::new().unwrap();
    let dsl = fake_dsl(parent.path());

    for _ in 0..2 {
        // the retry must not be blocked by the failed attempt
        cli(&tools)
            .current_dir(work.path())
            .args(["create", "my-app", "--dsl-path"])
            .arg(&dsl)
            .assert()
            .failure()
            .code(1)
            .stderr(predicate::str::contains("already exists").not());
    }
}

#[test]
fn create_writes_a_light_and_dark_theme() {
    let (_work, project, _dsl) = create_dsl(&["my-app"]);
    let read = |path: &str| fs::read_to_string(project.join(path)).unwrap();

    // Android: the light theme in values/, the dark one in values-night/,
    // both pointing at the palette in colors.xml
    let res = "android/app/src/main/res";
    let light = read(&format!("{res}/values/themes.xml"));
    let dark = read(&format!("{res}/values-night/themes.xml"));
    let colors = read(&format!("{res}/values/colors.xml"));
    assert!(
        light.contains("parent=\"Theme.Material3.Light.NoActionBar\""),
        "{light}"
    );
    assert!(light.contains("<item name=\"colorPrimary\">@color/md_theme_light_primary</item>"));
    assert!(
        dark.contains("parent=\"Theme.Material3.Dark.NoActionBar\""),
        "{dark}"
    );
    assert!(dark.contains("<item name=\"colorPrimary\">@color/md_theme_dark_primary</item>"));
    assert!(colors.contains("<color name=\"md_theme_light_primary\">#6366F1</color>"));
    assert!(colors.contains("<color name=\"md_theme_dark_primary\">#4F52DD</color>"));

    // Rust: the same palette, light and dark, which App::theme returns
    let theme = read("rust/src/theme.rs");
    assert!(
        theme.contains("pub const LIGHT: Palette = Palette {"),
        "{theme}"
    );
    assert!(
        theme.contains("pub const DARK: Palette = Palette {"),
        "{theme}"
    );
    assert!(theme.contains("    primary: 0xFF63_66F1,"), "{theme}");
    assert!(theme.contains("    primary: 0xFF4F_52DD,"), "{theme}");
    let lib = read("rust/src/lib.rs");
    assert!(lib.contains("mod theme;"), "{lib}");
    assert!(lib.contains("fn theme(&self) -> Theme {"), "{lib}");
    assert!(lib.contains(".typography(theme::TYPOGRAPHY)"), "{lib}");
    assert!(lib.contains(".mode(ThemeMode::System)"), "{lib}");
    let view = read("rust/src/sample/view.rs");
    assert!(view.contains("style: TextRole::HeadlineMedium"), "{view}");
    assert!(
        theme.contains("pub const TYPOGRAPHY: Typography = Typography {"),
        "{theme}"
    );
    assert!(
        view.contains("Button::filled(\"+1\", on_click: SampleMsg::Increment)"),
        "{view}"
    );

    // iOS: the accent color, named in project.yml
    let accent = read("ios/Sources/Assets.xcassets/AccentColor.colorset/Contents.json");
    assert!(accent.contains("\"value\" : \"dark\""), "{accent}");
    assert!(
        project
            .join("ios/Sources/Assets.xcassets/Contents.json")
            .is_file()
    );
    let yml = read("ios/project.yml");
    assert!(
        yml.contains("ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME: AccentColor"),
        "{yml}"
    );
}

#[test]
fn create_registers_a_url_scheme_for_deep_links() {
    let (_work, project, _dsl) = create_dsl(&["my-app"]);
    let read = |path: &str| fs::read_to_string(project.join(path)).unwrap();

    let manifest = read("android/app/src/main/AndroidManifest.xml");
    assert!(
        manifest.contains("<data android:scheme=\"my-app\" />"),
        "{manifest}"
    );
    assert!(
        manifest.contains("android.intent.category.BROWSABLE"),
        "{manifest}"
    );
    // Inside the activity, next to its launcher filter.
    let filter = manifest.find("android:scheme").unwrap();
    assert!(filter < manifest.find("</activity>").unwrap());

    let yml = read("ios/project.yml");
    assert!(yml.contains("CFBundleURLSchemes: [my-app]"), "{yml}");
    let swift = read("ios/Sources/MyAppApp.swift");
    assert!(
        swift.contains(".onOpenURL { url in KrabikPlugins.open(url) }"),
        "{swift}"
    );
}
