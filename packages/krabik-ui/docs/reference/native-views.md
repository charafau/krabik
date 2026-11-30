# Native views

The framework draws what Android and iOS have in common. Anything else is a native view: a view
made by Kotlin and Swift code that Rust places and lays out like any other node. There are two
ways to get one:

- **`NativeView`**: the application registers its own view under a name on each platform.
  Properties and events are strings. Good for a view only this app needs.
- **A plugin view**: a crate whose Rust API declares typed properties and events, with the
  Kotlin and Swift sides generated (see [Write a plugin](../recipes/write-a-plugin.md)). The
  three below live in `plugins/`. To use one, add the crate to the app's `rust/Cargo.toml` and
  run `krabik plugin sync` (`krabik run` does it too).

Every native view needs a size. Without one it is as wide as it may be and 200 points high.

## NativeView

A view made by the application's own Kotlin and Swift code, found by name.

**Android:** the app's `View`, inside a `FrameLayout` host · **iOS:** the app's `UIView`, inside a
`UIView` host

**Create:** `NativeView::new(name)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `prop(key, value)` | `impl Into<String>`, `impl Into<String>` | none | Tells the view a property. A later value for the same key replaces the earlier one. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_event` | `String` | The view sent a string (`emit("…")` on either platform). |

```rust,ignore
NativeView::new("map")
    .prop("place", &self.place)
    .height(220)
    .on_event(Msg::Map)
```

The platform side, registered before the first screen is shown:

```kotlin
KrabikNativeViews.register("map") { context, emit -> MapView(context, emit) }
```

```swift
KrabikNativeViews.register("map") { emit in MapView(emit: emit) }
```

**Notes:** the view's `update(props)` runs at first and whenever a property changes, on the main
thread. A name nothing is registered under shows an empty view and is logged once. In a
recycled list the view is created and dropped with its row. [Embed a native
view](../recipes/embed-a-native-view.md) has the whole walk-through.

Source: [`rust/src/widgets/native_view.rs`](../../rust/src/widgets/native_view.rs),
[`KrabikNativeViews.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikNativeViews.kt),
[`KrabikNativeViews.swift`](../../shared/ios/KrabikNativeViews.swift) · Showcase page: "Native views"

## Rating

A row of stars the user can tap. From the `krabik-rating` plugin.

**Android:** `RatingBar` · **iOS:** a `UIStackView` of star buttons

**Create:** `Rating::new(stars: i32)` (`use krabik_rating::Rating;`)

| Option | Type | Default | What it does |
|---|---|---|---|
| `out_of` | `Option<i32>` | `None` (five) | How many stars there are. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_changed` | `i32` | The user tapped a star; how many are filled now. |

```rust,ignore
Rating::new(self.stars)
    .on_changed(Msg::Rated)
    .width(240)
    .height(56)
```

**Notes:** store the reported count in `update` and pass it back as `stars`. On iOS a tap only
reports, so the stars change when Rust says so; Android's `RatingBar` fills the tapped star
itself.

Source: [`plugins/krabik-rating`](../../plugins/krabik-rating) · Showcase page: "Native views"

## WebView

A web page inside the application. From the `krabik-webview` plugin.

**Android:** `android.webkit.WebView` · **iOS:** `WKWebView`

**Create:** `WebView::new(url: String)` (`use krabik_webview::WebView;`)

| Option | Type | Default | What it does |
|---|---|---|---|
| `javascript` | `Option<bool>` | `None` (on) | `Some(false)` stops pages running JavaScript. |
| `without_javascript()` | | | The same as `javascript(Some(false))`. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_navigate` | `String` | A page finished loading, including pages the user reached by following links; the payload is its address. |

```rust,ignore
WebView::new("https://example.com/help".into())
    .on_navigate(Msg::Visited)
    .width_percent(1.0)
    .height(400)
```

**Notes:** only an address the application newly gives is loaded; links the user followed are left
alone until then. `data:` URLs work, which needs no network. An Android app needs the
`INTERNET` permission in its manifest to load pages from the network.

Source: [`plugins/krabik-webview`](../../plugins/krabik-webview) · Showcase page: "Native views"

## VideoPlayer

A video from an address that starts as soon as it is loaded. From the `krabik-video` plugin.

**Android:** `VideoView` · **iOS:** an `AVPlayerLayer` with `AVQueuePlayer`

**Create:** `VideoPlayer::new(url: String)` (`use krabik_video::VideoPlayer;`)

| Option | Type | Default | What it does |
|---|---|---|---|
| `looping` | `Option<bool>` | `None` (loops) | `Some(false)` stops at the end. |
| `muted` | `Option<bool>` | `None` (sound on) | `Some(true)` plays without sound. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_playing` | none | The video loaded and started. |
| `on_failed` | none | The video could not be loaded or played. |

```rust,ignore
VideoPlayer::new(self.video_url.clone())
    .muted(Some(true))
    .on_playing(Msg::Playing)
    .on_failed(Msg::Failed)
    .width_percent(1.0)
    .height(190)
```

**Notes:** there are no playback controls; the video plays while it is on screen. An Android app
needs the `INTERNET` permission to play from the network.

Source: [`plugins/krabik-video`](../../plugins/krabik-video) · Showcase page: "Native views"
