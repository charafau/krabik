# Plugins

A plugin brings native code an app cannot get from the framework: a platform API (permissions,
the camera, sensors, payments) or a native view (a map, a rating bar, a chart). It is the same
idea as a Flutter plugin or a React Native module, with one difference that shapes the rest: the
API is written once, in Rust, and the Kotlin and Swift sides are generated from it. Values cross
as the platforms' own objects, through JNI and the Objective-C runtime; nothing is encoded into
text on the way.

This chapter describes how plugins work. [Write a plugin](../recipes/write-a-plugin.md) is the
walk-through, and decision 14 in [Why it is built this way](decisions.md) says why it is built
like this.

## What a plugin is

One Rust crate:

```text
krabik-permissions/
  Cargo.toml        [package.metadata.krabik.plugin]: where the native sides are
  src/lib.rs        #[krabik_ui_dsl::plugin(channel = "...")] pub mod api { ... }
  tests/generated.rs  fails when the generated files are older than the API
  android/          a Gradle library module
    build.gradle.kts
    src/main/java/dev/krabik/permissions/
      PermissionsPlugin.kt               written by the plugin's author
      KrabikPermissionsGenerated.kt      written by `krabik plugin generate`
  ios/Sources/
    KrabikPermissionsPlugin.swift        written by the plugin's author
    KrabikPermissionsGenerated.swift     written by `krabik plugin generate`
```

An app uses it by adding one line to `rust/Cargo.toml`. `krabik run` (or `krabik plugin sync`)
links the native sides into the app's Android and iOS projects. Four plugins live in
`plugins/`: `krabik-permissions` (calls, no view), and the views `krabik-rating` (a star
rating), `krabik-webview` (the platform's web view) and `krabik-video` (a video player). The
showcase app uses all four on its "Native views" page.

## The API module

```rust,ignore
#[krabik_ui_dsl::plugin(channel = "krabik.permissions")]
pub mod api {
    pub enum Permission { Camera, Microphone }
    pub enum Status { Granted, Denied, PermanentlyDenied }

    pub trait Permissions {
        fn check(permission: Permission) -> Status;
        fn request(permission: Permission) -> Status;
        #[stream]
        fn changes(permission: Permission) -> Status;
    }

    #[view]
    pub struct Rating {
        #[arg]
        pub stars: i32,
        pub out_of: Option<i32>,
        #[event]
        pub changed: i32,
    }
}
```

The module can hold:

- **Structs and enums**: the data that crosses. Field and parameter types are `bool`, `i32`,
  `i64`, `f64`, `String`, `Vec<u8>` (bytes), `Vec<T>`, `Option<T>`, `HashMap<String, T>`, and the
  module's own structs and enums. Enums have no data. Anything else is a compile error that names
  the supported types.
- **Traits**: one call per function, which answers once. A function marked `#[stream]` sends any
  number of values. Functions take no `self`: they are calls into native code, not methods of a
  Rust value. They take at most eight parameters; pass a struct for more.
- **Structs marked `#[view]`**: a native view. Fields marked `#[event]` are what the view reports.
  The other fields are what Rust tells it, and the ones marked `#[arg]` are constructor arguments.
- **`use` items**.

`#[plugin]` adds `Clone`, `Debug` and `PartialEq` to the types (enums also get `Copy`, `Eq` and
`Hash`), so the module must not derive those itself, and implements
[`NativeValue`](#how-values-cross) for each. It replaces each trait with a unit struct of the
same name:

| Declared | What the app calls |
|---|---|
| `fn request(permission: Permission) -> Status;` | `Permissions::request(permission, Msg::X) -> Command<Msg>`, and `Msg::X` receives `Result<Status, PluginError>` |
| `#[stream] fn changes(permission: Permission) -> Status;` | `Permissions::changes("key", permission, Msg::X) -> Subscription<Msg>`, returned from `subscriptions` |
| `#[view] struct Rating { #[arg] stars, out_of, #[event] changed }` | `Rating::new(stars).out_of(Some(10)).on_changed(Msg::Rated)`, with every style method (`.width`, `.padding`, `.key`…) |

Each trait has its own channel, `{channel}.{Trait}` (here `krabik.permissions.Permissions`), which
names it in messages, and each view its own name, `{channel}.{Struct}`, which its factory is
registered under.

`PluginError` has three cases. `MissingPlugin` means the trait has no native side: the plugin is
not linked (run `krabik plugin sync`), or its `onAttach` never called `setUp`.
`Native { code, message }` is a failure the plugin reported, or an exception its method threw.
`Decode` means an answer did not have the declared type, or the generated bridge has no method
the Rust side expects: the generated files are older than the Rust side.

## The generated Kotlin and Swift

`krabik plugin generate`, run in the plugin's directory, writes one Kotlin file and one Swift
file. The code lives in `plugin-codegen/`, which the `#[plugin]` macro also uses, so the Rust side
and the native sides read the API with the same parser. For the module above, the files contain:

- **The types.** Kotlin gets a `data class` (its fields `@JvmField`) and an `enum class`. Swift
  gets a `struct` and an `@objc enum` with `Int32` raw values, nested in an enum named after the
  crate (`KrabikPermissions.Status`). Each Swift struct also gets an `NSObject` subclass,
  `…Box`, that it crosses as, and `init(native:)` and `native` to convert.
- **An interface per trait.** Kotlin:

  ```kotlin
  interface Permissions {
      fun check(permission: Permission, result: KrabikResult<Status>)
      fun changes(permission: Permission, stream: KrabikStream<Status>): () -> Unit
      companion object { fun setUp(binding: KrabikPluginBinding, api: Permissions) }
  }
  ```

  The Swift side is the same shape:
  `protocol Permissions { func check(permission:result:) }`, plus
  `KrabikPermissions.setUp(binding, permissions: self)`.
- **A bridge per trait**: what Rust calls. Kotlin gets an `object PermissionsBridge` with one
  `@JvmStatic` method per call, Swift a class `KrabikPermissions_PermissionsBridge` with one class
  method per call. Each takes the call's number and its arguments, and calls the implementation
  `setUp` installed.
- **Per view:**
  - a props type (`RatingProps`);
  - an interface the author implements (Kotlin `RatingView : KrabikNativeView` with
    `update(props: RatingProps)`, Swift `protocol RatingView { var view; func update(_:) }`);
  - a class with one typed method per event (`events.changed(3)`);
  - `register(binding, factory)`.

The plugin's author implements the interfaces. They never touch JNI or the Objective-C runtime,
and they answer through `result.success(value)` or `result.error(code, message)`
from any thread. A stream's `success` returns `false` once nobody listens; the stream should
then stop.

The generated files are committed with the plugin, as Pigeon's are, and not produced during the
build. Gradle compiles Kotlin before the cargo task runs, and Xcode would need a build phase to
run Rust before Swift. Committed files also review like any other code. The cost is that someone
can forget to regenerate, so every plugin keeps this test:

```rust,ignore
#[test]
fn generated_files_are_current() {
    krabik_plugin_codegen::assert_current(env!("CARGO_MANIFEST_DIR"));
}
```

## Linking a plugin into an app

```toml
[package.metadata.krabik.plugin]
android = { package = "dev.krabik.permissions", plugin = "PermissionsPlugin" }
ios = { plugin = "KrabikPermissionsPlugin", frameworks = ["AVFoundation", "Photos"],
        packages = [{ name = "Lottie", url = "https://github.com/airbnb/lottie-spm", from = "4.5.0" }],
        info_plist = ["NSCameraUsageDescription"] }
```

`krabik plugin sync` asks `cargo metadata` for the app crate's dependencies and keeps every
package that has this table. It then writes, with paths relative to the app:

| File | What it does |
|---|---|
| `android/krabik-plugins.settings.gradle.kts` | Included by `settings.gradle.kts`. Adds `:krabik-plugin-<crate>` for each plugin's `android/` module, plus `:krabik-plugins`. |
| `android/krabik-plugins/` | A library module the app depends on. It depends on every plugin and holds `dev.krabik.generated.GeneratedPluginRegistrant`. `crates.txt` lists the plugin crates, so the cargo task rebuilds when one changes. |
| `ios/krabik-plugins.yml` | Included by `project.yml`. Adds each plugin's Swift sources to the app target, plus its frameworks and Swift packages. |
| `ios/KrabikPlugins/GeneratedPluginRegistrant.swift` | `@objc(KrabikGeneratedPluginRegistrant)`, which creates each plugin and calls `onAttach`. |

An app without plugins gets these files too, empty, because the Gradle settings and `project.yml`
include them unconditionally. `krabik create --with-dsl` writes them, and the repository's apps
commit them.

`krabik run` calls `sync` before it builds, on both platforms. A build started from Android Studio
or Xcode does not. When `rust/Cargo.lock` is newer than the linked files, Gradle and the Xcode
build phase print a warning that suggests running `krabik plugin sync`.

On iOS, every plugin's Swift sources are compiled into the app's one module, which is why the
generated types live inside an enum per plugin. The author's own top-level classes must have
names no other plugin uses, so give them the plugin's prefix (`KrabikRatingStars`). `sync`
warns when a plugin's `info_plist` keys are not set in `project.yml`
(`INFOPLIST_KEY_NSCameraUsageDescription: ...`). Android merges each library's manifest by
itself.

## How values cross

Nothing is encoded into text. Rust calls the generated bridge directly, through JNI on Android
and the Objective-C runtime on iOS, and passes each argument as the platform's own value:

| Rust | Kotlin (JNI) | Swift (Objective-C runtime) |
|---|---|---|
| `bool`, `i32`, `i64`, `f64` | `Z`, `I`, `J`, `D`, unboxed | `BOOL`, `int32_t`, `int64_t`, `double`, unboxed |
| `String` | `String` | `NSString` |
| `Vec<u8>` | `ByteArray` | `NSData` |
| `Vec<T>` | `java.util.List` (`ArrayList`) | `NSArray` |
| `HashMap<String, T>` | `java.util.Map` (`HashMap`) | `NSDictionary` |
| `Option<T>` | nullable; a number boxed (`Integer`) | `nil`; a number boxed (`NSNumber`) |
| struct | the `data class`, made with its constructor, read through its fields | the `…Box` object, made with `new`, written and read through its properties |
| enum | the `enum class` constant, read by `ordinal()` | `int32_t`, the `@objc` enum's raw value |

Inside a list, a map or an `Option`, numbers and booleans are boxed, as both platforms require,
and `None` inside a collection is `NSNull` on iOS.

The trait behind this is `krabik_ui_dsl::plugin::NativeValue`. Its methods exist only for the
platform being built: `to_java`/`from_java` with a JNI `Env` on Android, `to_objc`/`from_objc`
on iOS, and `to_host`/`from_host` on any other target, where a small `HostValue` stands in for
native objects so that tests run without a device. The framework implements it for the basic
types, `#[plugin]` for the module's structs and enums. A type the generator does not know cannot
appear in an API module yet, even with a `NativeValue` written by hand, because the generator
would not know its Kotlin and Swift names.

The names Rust calls are fixed by the generator, so the three sides cannot disagree:

| | Android | iOS |
|---|---|---|
| bridge | `{package}/{Trait}Bridge`, static method `{method}(J…)V` | `{Namespace}_{Trait}Bridge`, selector `{method}:{param}:…:reply:` (`events:` for a stream) |
| struct | `{package}/{Struct}`, constructor taking every field in order | `{Namespace}_{Struct}Box`, properties named like the fields |
| enum | `{package}/{Enum}`, static field per variant | raw value `0, 1, …` in declaration order |

The package and namespace come from the plugin's `Cargo.toml`, which the `#[plugin]` macro reads
as `krabik plugin generate` does. Generated Kotlin classes are marked `@KrabikNative`, which the
framework's R8 rules keep, names and members, in a minified release.

## The transport

```text
update()                          -> Command { Job::Platform(invocation, reply) }
Session::apply                    -> keeps the call in its outbox
Session::render_all (UI thread)   -> transport::begin_call(mailbox, reply) = id
                                  -> Platform::invoke_plugin(cx, id, invocation)
  Android: PermissionsBridge.request(id, Permission.Camera)     (CallStaticVoidMethod)
  iOS:     [KrabikPermissions_PermissionsBridge request:id permission:0 reply:block]
  -> the plugin's method -> result.success(Status.Granted) from any thread
  Android: KrabikPlugins.nativeReply(id, value)       iOS: block(value, nil, nil)
-> transport::finish_call(id, NativeObject) -> reply decodes it as Status -> mailbox.post
-> Session::drain -> update(Msg::X(Ok(Status::Granted)))
```

Some points that are not visible in the diagram:

- **A call is a kind of job, not work on a thread.** `Command` holds `Job::Work` (a closure run by
  the executor) or `Job::Platform` (a call). `command::run` starts the work and hands the calls
  back to the session. The session makes them on the UI thread at its next render, the only
  place it has the JNI environment or the main-thread marker. Most platform APIs must be started
  there anyway: a permission prompt, the photo picker, a view controller. On Android it is also
  where `FindClass` sees the app's class loader.
- **An invocation is data.** It is the call's target (the generated names above) and its
  arguments as a tuple of `NativeValue`s. A subscription whose arguments change under the same key
  is restarted, because the session compares invocations by target and arguments.
- **Answers are objects until someone reads them.** An answer arrives as a `NativeObject`: a JNI
  global reference, or a retained Objective-C object. The call's reply closure, which knows the
  declared type, decodes it at once on the thread that answered. Failures arrive as a code and a
  message, never as an object.
- **Answers do not look for a session.** The table of waiting calls (`plugin/transport.rs`) is a
  static, and each entry holds the application's mailbox, which outlives sessions. A permission
  prompt that is still open while Android recreates the activity therefore still delivers its
  answer, to the next session.
- **Hot reload.** The tables are statics of the framework copy the platform's entry points belong
  to. The session runs from that copy too, even when the application's code comes from a newer
  library, and it makes the iOS reply blocks, so a call made by new code is recorded where its
  answer will look. Decoding needs no static: a `NativeObject` carries the `JavaVM` it came from.
  See [Hot reload](hot-reload.md).
- **Streams are subscriptions.** They are compared by key after every message, like timers: the
  session tells the platform to `listen` to a new one and `cancel` one that went away. When the
  app goes to the background its streams stop and are cancelled at the next render. A stream that
  ended without being cancelled (its session was dropped) is stopped by its next event: the
  platform's event call returns `false` and the plugin is told to cancel.
- **Views.** A plugin view is a `NativeView` that carries its properties as one value, the props
  struct, instead of strings. Its `PartialEq` decides whether the view is updated; then the
  platform gets the props as a Kotlin `RatingProps` or a Swift `RatingPropsBox`
  (`KrabikNativeViews.updateTyped`). Events come back as a name and a native value through
  `NodeEvent::Native { event, value }`. The Rust builder keeps one handler per event name and
  drops values that do not decode, with a log line. A `NativeView` made by hand still uses
  string properties and a string event with an empty name.

The platform side of the transport is small:

| | Android | iOS |
|---|---|---|
| Rust → native | `rust/src/plugin/native/android.rs`: the bridge's static methods | `rust/src/plugin/native/ios.rs`: the bridge's class methods |
| native → Rust | `KrabikPlugins.nativeReply`, `nativeFail`, `nativeEvent`, `nativeStreamFail` (`rust/src/android/plugins.rs`) | the blocks made in `rust/src/ios/plugins.rs` |
| Runtime and binding | `shared/android/.../KrabikPlugins.kt` | `shared/ios/KrabikPlugins.swift` |
| Attaching | `KrabikActivity.onCreate` → `KrabikPlugins.install` | the first call or view → `KrabikPlugins.install()` |
| Activity hooks | the binding forwards permission results, activity results and new intents | `KrabikPlugins.open(url)` for the app to call from `.onOpenURL` |

## Testing

- **The Rust side** needs no device. `Permissions::request(...)` is a `Command`. The framework's
  own tests (`rust/src/plugin/tests.rs`, `rust/src/plugin/native/tests.rs`) check where a call
  goes and the arguments it sends, and decode answers, all as `HostValue`s; the session tests
  check calls, streams and a missing plugin against a fake platform.
- **The generator** compares its output for a sample API with golden files
  (`plugin-codegen/tests/golden/`). The Swift golden file typechecks against `shared/ios`.
- **On devices**, the harness's "Plugin bridge" page sends a test plugin
  (`harness/plugins/krabik-echo`) a struct with a field of every kind, plus unboxed arguments,
  and checks that the same value comes back; a failure and a stream from another thread are
  checked too (`PluginBridgeTest`, `GalleryUITests.testPluginBridge`). The showcase has Espresso
  and XCUITest cases for both sample plugins, including the real iOS camera alert.

## Limits

- **View size:** a native view is never measured. It takes the size Rust gives it, as any
  `NativeView` does.
- **Calls on one view:** there is no way to call a method on one view instance, such as moving a
  map. Use view properties, or a trait call that the plugin routes to its views itself.
- **Enums with data** are not supported yet; use a struct.
- **Other types**, such as a bitmap or an opaque native handle, cannot appear in an API module,
  even with a hand-written `NativeValue`.
- **No CocoaPods:** iOS dependencies come from Swift packages only.
- **Unpublished framework:** plugins refer to the framework by path, like apps.
