# Krabik UI DSL — Roadmap & Status

How the framework works is described in the [documentation](docs/README.md). This file tracks
status: what is done, what is left, and what is known to be rough.

**Where things stand.** Sections 1 to 10 are done, and section 11, the missing widgets, is in
progress. What is left needs
something this machine does not have (a GitHub remote, a physical iPhone) or is a follow-up; see
the "Remaining" section below. What comes next is chosen from the comparison with Flutter in
[MISSING.md](MISSING.md): text styling was first (section 10), screen information and the
keyboard are next.

---

## Done ✅

> The entries below are a log, oldest first. Sections 1 to 5 were written before the
> restructure (section 6): file names such as `rust/src/android.rs`, string actions and
> `Event::…` in them refer to code that has since been reorganized. The commit-by-commit account
> of sections 6 to 9 is in [docs/design/history.md](docs/design/history.md).

### 1. Decouple Application Code from Platform Renderer ✅

Application logic is fully decoupled from the renderer.

- `rust/src/app.rs` defines the `App` trait:
  ```rust
  pub trait App: Send + 'static {
      fn view(&self) -> Widget;
      fn handle(&mut self, event: Event<'_>) -> bool;
  }
  ```
- `AndroidState` uses `Box<dyn App>`.
- `set_app_factory()` lets users register their own app.
- Demo gallery lives in [`rust/src/gallery.rs`](rust/src/gallery.rs), not hardcoded in `android.rs`.

### 2. Implement the iOS Renderer ✅

The iOS app drives UIKit directly from Rust through a raw C ABI, mirroring the
Android renderer's JNI surface. The Swift side is a single `RustRootView` that
forwards its viewport and owns no UI logic.

| Milestone | Result |
|---|---|
| **M0 — build spike** | The staticlib builds for `aarch64-apple-ios-sim` and the app renders in the simulator. |
| **M1 — Rust FFI skeleton** | [`ios.rs`](rust/src/ios.rs) behind `#[cfg(target_os = "ios")]`: handle-keyed `Mutex<HashMap<u64, IosState>>` with `create / render / destroy` and typed event entry points mirroring Android. |
| **M2 — measurement** | `IosMeasure` measures `NSString` text with `UIFont` attributes, including size/weight/max-lines. |
| **M3 — UIKit widgets** | `UILabel`, `UIButton`, `UISwitch`, `UITextField`, `UIImageView`, `UIScrollView`, `UICollectionView` (recycled lists), plus gradients (`CAGradientLayer`), borders, radii, opacity, elevation, and accessibility labels. |
| **M4 — root view + parity** | [`RustRootView.swift`](ios/Sources/RustRootView.swift) replaces the placeholder; a UI test drives all ten gallery demos (counter, layouts, typography, alignment, scroll, form, media, styling, controls) and passes on the simulator. |
| **M5 — CI** | The `ios` job in [`ci.yml`](../../../.github/workflows/ci.yml) lints and builds the `aarch64-apple-ios-sim` static library. Like the Android job, it was validated locally only so far. |

Implementation notes:

- Uses `objc2` / `objc2-ui-kit` / `objc2-foundation` / `objc2-quartz-core` rather than UniFFI.
- Actions use `UIControl::addAction_forControlEvents` with `RcBlock` handlers.
- Events are deferred to the next main-queue turn; viewport re-renders from
  `layoutSubviews` are coalesced and deferred the same way, so UIKit can never
  re-enter the state mutex while a handler is rendering.
- `UITextField` keyboard/return-key setters go through raw `objc_msgSend`
  because UIKit implements them via message forwarding; the trait getters are
  read the same way (objc2's debug-time method verification rejects them).
- Field updates skip redundant placeholder/keyboard/secure-entry setters, so a
  re-render between keystrokes no longer pokes the text input system.
- Remote URL images download through `NSURLSession`: one download per URL, an
  in-memory cache with in-flight de-duplication, decoded off the main thread
  and applied on the main queue only while the view still expects that URL.
- Recycled lists are a `UICollectionView` whose data source and flow-layout
  delegate are Rust classes. Variable row heights come from the runtime's
  measurement pass; count/height changes schedule a `reloadData` and
  revision-only changes diff the visible cells in place. Both run on the next
  main-queue turn, outside the render lock, because UIKit may query the data
  source synchronously.

### 2b. Standalone example app ✅

[`example/`](example/) documents the consumption pattern: a standalone Rust
crate (`krabik-ui-dsl-example`) that path-depends on the DSL, implements its
own checklist app, and registers it through `set_app_factory` — plus a platform
shell for each renderer:

- **iOS** — an Xcode project whose Swift host calls the C function
  `krabik_ui_dsl_example_install` at startup and hosts the root view.
- **Android** — a Gradle project whose `MainActivity` calls the JNI entry point
  `ExampleBridge.install`, exported by the example `cdylib`. The crate builds
  as `staticlib` + `cdylib`, and the Gradle task cross-compiles it for the
  selected ABIs and copies the `.so` into `jniLibs`.

Both Android shells compile the Kotlin view layer from
[`shared/android/src/main/java`](shared/android/src/main/java) through a shared
Gradle source set, so the widgets and `KrabikActivity` exist once. Each
`MainActivity` only loads its own native library (`krabik_ui_dsl` for the
harness, `krabik_ui_dsl_example` for the example) and installs an app factory
when it has one.

Per-note delete buttons are built with dynamic actions
(`format!("note:delete:{index}")`) and covered by an XCUITest and an Espresso
test. The example crate builds a `cdylib` alongside its `staticlib`, and the
DSL crate exposes `rlib`/`cdylib`/`staticlib` so consumers can link and load it.

Android event entry points try-lock the state map and drop the event when a
render holds it. All event dispatch and `nativeRender` run on the main thread,
so contention can only mean a widget listener fired synchronously during a
render and re-entered the entry point; blocking there would deadlock the UI.

### 2c. Todo example apps ✅

Two standalone todo apps sit beside the checklist example and show how a real
application is built on the DSL:

- [`example-todo/`](example-todo/) (`krabik-ui-dsl-todo`) is the widget
  showcase: a recycled list of checkbox rows with per-row delete, radio-button
  filters (`All` / `Active` / `Done`), a priority slider, a progress indicator,
  a sort switch, a text field with add/submit, and clear-completed.
- [`example-todo-minimal/`](example-todo-minimal/)
  (`krabik-ui-dsl-todo-minimal`) keeps only the core loop: add, toggle, delete
  and clear completed, all in a recycled list.

Each app has its own `rust/` crate, Xcode project and Gradle project, so it can
be built and installed independently of the others:

| App | Android application id | iOS bundle id | Native library |
|---|---|---|---|
| Showcase | `com.example.krabik_ui_dsl_todo` | `com.example.krabik-ui-dsl-todo` | `krabik_ui_dsl_todo` |
| Minimal | `com.example.krabik_ui_dsl_todo_minimal` | `com.example.krabik-ui-dsl-todo-minimal` | `krabik_ui_dsl_todo_minimal` |

Both crates export a C install function (`krabik_ui_dsl_todo_install`,
`krabik_ui_dsl_todo_minimal_install`) and a JNI install entry point
(`TodoBridge.install`, `MinimalTodoBridge.install`). Rust unit tests cover the
state transitions; XCUITest and Espresso suites drive the same add/complete/
filter/slider/clear flow through the native widgets.

The recycled list disables `RecyclerView.ItemAnimator`: every render revision
calls `notifyItemRangeChanged`, and the default animator rebinds holders often
enough to clear the per-row action map and flicker focused fields.

### 2d. Widget showcase ✅

[`example/`](example/) is now a one-page-per-widget catalog instead of only a
checklist. The home page lists every widget, each entry opens a page that
demonstrates it in isolation, and the checklist is preserved as a page.

Navigation is application state: a `Page` enum and `page:*` actions. No
navigation primitive was added to the DSL yet; this keeps the showcase
independent of that future design.

The catalog covers `Text`, `Button`, `TextField`, `Switch`, `Checkbox`,
`RadioButton`, the new `RadioGroup`, continuous and stepped `Slider`, `Progress`,
the new indeterminate `Spinner`, `Image`, `ScrollView`, windowed and recycled
`List`, layouts and styling. `krabik.webp` is bundled in both shells for the
image page.

### 2e. Date picker ✅

`DatePicker` uses platform-independent `DateValue`, `TimeValue` and
`DatePickerValue` types. One widget covers three value kinds:

- **Date** — `DatePicker::new(date)` reports `Event::DateChanged { action, date }`.
- **Time** — `DatePicker::time(time)` reports `Event::TimeChanged { action, time }`.
- **Date and time** — `DatePicker::date_time(date, time)` reports
  `Event::DateTimeChanged { action, date, time }`.

Two presentation modes are available:

- **Compact** — a field; Android opens the native date/time dialog, iOS uses a
  compact `UIDatePicker`.
- **Inline** — an always-visible picker (`DatePicker`/`TimePicker` on Android,
  inline `UIDatePicker` on iOS).

`.range(min, max)` and `.time_range(min, max)` set inclusive bounds. Android
applies them to the native pickers and clamps values; iOS maps dates to
`minimumDate`/`maximumDate` and the runtime clamps every reported value, so a
date-and-time value also respects the time bound on the first and last day.

Dates are converted through calendar components at local noon so daylight
saving cannot shift the selected day; time-only values use the reference date
2000-01-01. The controls demo and the widget showcase exercise every kind.

### 2f. Native presentation and navigation ✅

The runtime now supports multiple native hosts per application session:

- **Session/host core** — one `App` instance, one `RustRootView`/host per main
  screen, navigation screen and modal. Events carry a host id; each host owns
  its runtime, scroll/focus and recycled-row state.
- **Dialog** — `App::dialog` returns a structured `Dialog` (title, message,
  buttons with default/cancel/destructive roles) shown as the system alert:
  `UIAlertController` on iOS, a Material alert dialog on Android. Buttons
  dispatch `Event::Click`.
- **BottomSheet** — `App::sheet` returns a `BottomSheet` with Rust content. The
  platform supplies the surface and sizes the sheet to its content: a Material
  `BottomSheetDialogFragment` on Android, `UISheetPresentationController` on
  iOS. Swiping it away dispatches the sheet's dismiss action.
- **Navigation** — the app implements `navigation()` and `screen(key)`; Android
  mirrors the stack with AndroidX fragments and a toolbar, iOS with
  `UINavigationController`. Rust remains the source of truth for the stack:
  Android does not use the fragment back stack, and a covered screen keeps its
  view, so popping reveals it as the user left it.
- **Back** — Android's system/toolbar back dispatches `Event::Back` through the
  AndroidX `OnBackPressedDispatcher`; the app pops a screen, closes a modal or
  returns to the catalog before the Activity exits. iOS navigation uses the
  native bar's Back item.
- **Transitions** — each `Screen` carries a `ScreenTransition::Slide`, `Fade`
  or `None`. Android uses shared slide/fade fragment animation resources, with
  the entering screen above on push and the leaving screen above on pop; iOS
  keeps the native navigation push for slides and uses a native `CATransition`
  cross-fade otherwise. The Motion section has a Page transitions demo, and
  the Bottom sheet catalog entry is now a page with an Open button.

The widget showcase itself is now a native navigation stack: every widget page
is a screen, Dialog is the system alert and Bottom sheet is a modal host. Android instrumented
tests and iOS XCUITests cover push/pop, system back, dialog dismissal and sheet
dismissal.

### 2g. Tabs ✅

`TabBar` is a native tab selector: Android uses a horizontal custom
`KrabikTabBar` built from weighted `TextView`s, iOS uses
`UISegmentedControl`. Tapping a tab reports
`Event::Selected { action, index }`; the application owns the index and passes
it back with `.selected(index)`.

`Tabs` is a plain composition of a `TabBar` above one application-owned child.
It does not create a native tab controller or per-tab navigation stacks; the
app decides which content to build for the current index. The widget showcase
has a Tabs page covering both the composed container and a standalone bar.

### 2h. Implicit animations ✅

`Style` can opt into an implicit transition with `.animate(duration_ms)`,
`.animation(Animation)`, or `.animation_curve(AnimationCurve)`. Entry and exit
use `.animate_enter(ms)` / `.animate_exit(ms)` with the same curve builders.
Animation metadata travels with layout operations and removals from the
renderer diff; nodes without an animation behave exactly as before.

- **Frames and opacity** — Android moves views with a `ValueAnimator`, iOS
  uses `UIViewPropertyAnimator`.
- **Decoration** — background, gradient stops, border color/width and corner
  radii interpolate. Android also animates elevation; iOS animates the backing
  layer with `CABasicAnimation`.
- **Curves** — linear, ease-in, ease-out, ease-in-out, custom cubic Bezier and
  damped springs. iOS uses native timing parameters; Android maps springs to a
  damped-spring interpolator.
- **Enter/exit** — created nodes fade and scale in; removed nodes animate out
  before the platform detaches them. A recreated node cancels a pending exit.
- **Snapping** — viewport changes, recycled-row rebinds and zero durations
  apply immediately, so startup and rotation do not animate.
- **Hit-testing** — iOS drives frame animations from a `CADisplayLink` that
  updates the model frames on every tick, so touches hit the view where it
  actually is; Android already hit-tests against the live translation.
- **Accessibility** — Android respects the system animator duration scale and
  iOS skips animations when Reduce Motion is enabled.
- **Coverage** — the Motion section has four pages: Frames & opacity,
  Decoration, Enter & exit, and Curves & springs. They exercise spring frames,
  a cubic caption, fill/border/radius/elevation changes, fade/scale
  creation/removal and four timing curves; Rust renderer/frame-batch tests and
  both UI suites cover them.

### 2i. Pager, tabs view, bottom navigation and toolbar ✅

Four container/navigation widgets round out the native set:

- **Pager** — a horizontal, swipeable page container. Android uses a custom
  `KrabikPager` with `OverScroller` and velocity tracking; iOS uses a paging
  `UIScrollView`. Pages are ordinary Rust children laid out side by side.
  Swiping reports `Event::Selected`; programmatic selection scrolls the
  native pager in place.
- **TabsView** — a `TabBar` above a `Pager`; tab taps and page swipes share one
  action and one selected index.
- **BottomNavigation** — host-level chrome configured by
  `Screen::bottom_navigation`, like the toolbar: a Material
  `BottomNavigationView` on Android and a system `UITabBar` on iOS, each at
  its platform height and pinned to the bottom edge. Items use custom `Icon`
  values with optional platform-specific names (`drawable` / `sf`) and a
  shared fallback.
- **Toolbar** — host-level chrome configured by `Screen::toolbar`: subtitle,
  back title, hidden flag, and text actions with optional icons. Android uses
  the framework `Toolbar`; iOS uses the native navigation item. Toolbar
  actions dispatch `Event::Click`.

The showcase has a Containers section with View pager, Tabs view, Bottom
navigation and Toolbar pages, and platform tests cover swipes, tab sync,
destination changes and toolbar actions.

Per-tab navigation stacks and collapsing/large toolbars remain future work.

### 2j. Rendering & UX wins ✅

- **Disabled decoration** — `.enabled(false)` dims the fill, gradient stops,
  border and shadow the DSL paints (alpha × 0.4) while native text and controls
  keep their own disabled appearance. The rule lives in
  [`dim_color()`](rust/src/ui.rs), so Android and iOS agree.
- **Intrinsic sizing** — `Measure` gained `switch_size()` and `image_size()`.
  Android measures a framework switch and reads asset headers with
  `BitmapFactory`; iOS uses `UISwitch.intrinsicContentSize()` and the bundled
  `UIImage`. A fixed width or height derives the other image axis from the
  natural aspect ratio. Remote images keep the explicit-size fallback.
- **Motion polish** — iOS animates shadow opacity/radius/offset and gradient
  start/end points with Core Animation.
- **Exact hit-testing** — iOS frame animations run on a `CADisplayLink` that
  writes the interpolated frame into the model layer every tick. Touches
  therefore hit the view where it actually is, and the old interaction lock is
  gone; a departing view simply stops accepting touches.
- **Recycled-row cross-fade** — `List::row_transition(ms)` captures the previous
  holder content into an overlay and fades it out after the new widgets are in
  place. The holder is never withheld from reuse.

The showcase covers a disabled styled control, an intrinsic-size asset image
and a shuffled recycled list with row transitions; both UI suites assert them.

### 3b. Virtualized lists ✅

[`List`](rust/src/ui.rs) (`List::new(items).item_height(..).buffer(..).key(..).row(..)`)
expands during tree build into a native scroll container whose content is
`[top spacer, visible rows, bottom spacer]`. Only the rows around the viewport
become widgets and native views; the spacers give the scroll extent the full
list height, so rows keep their absolute content position and native scrolling
needs no repositioning when the window slides. `List::recycled()` uses a native
recycler (`RecyclerView` on Android, `UICollectionView` on iOS) instead of this
materialization; the rest of the section describes the windowed path.

- Rows are keyed, so their node identifiers stay stable across window changes.
- The runtime owns the scroll offset per list and rebuilds only when the
  visible index range moves; sub-row scrolls just update the stored offset.
- Rows may have different heights. A list without `.item_height()` materializes
  the window from an estimated height, measures the rows it built after layout,
  caches the heights by item key, and rebuilds (at most three passes) until the
  prefix sums and the window agree. The estimate is configuration, not derived
  state, so a scroll clamp cannot feed back into another rebuild.
- A list whose item keys change while keeping its node id (for example after a
  screen swap at the same tree position) discards its cached heights and scroll
  offset instead of applying them to the new items.
- `List::revision(u64)` lets the runtime skip the per-build key pass. When the
  revision, item count, width and estimate match, it reuses the cached prefix
  sums and calls the key builder only for the materialized rows. Measured
  heights patch the cached prefix in place, so the convergence passes stay
  O(window). Without a revision the list stays correct but is fully re-keyed on
  every build, which caps it at hundreds of rows.
- The runtime tracks native focus and pins the focused node's row into the
  window, so scrolling does not tear down a focused field. Clearing focus, or
  losing the node, releases the row. The pinned range stays contiguous, so a
  programmatic jump while a field is focused materializes the rows in between.
- `List::recycled()` swaps the windowed scroll container for a native recycler:
  the adapter asks Rust to build a row into the holder/cell it is about to show
  (`nativeBindRow` on Android, the collection-view data source on iOS), and a
  side map keeps the row's button, switch and text actions working even though
  the row is not part of the main tree. The holder's previous tree is cached and
  diffed on rebind, so a state change updates widgets in place instead of
  recreating the row. Rows may have a fixed height (`.item_height(..)`) or any
  height; without one, Rust measures the row and the holder wraps it.
- An app render bumps a revision stamped into every recycled list; the adapter
  rebinds its attached rows, which is how application state changes reach a row
  the recycler already owns. Unchanged widgets are not touched, so focus and
  text survive the rebind. iOS diffs the visible cells in place for a
  revision-only change, applies count changes as insert/delete batches, and
  invalidates the layout when row heights change.
- Android's `onViewRecycled` and iOS's `didEndDisplayingCell` report the
  holder/cell back to Rust, which drops the cached row tree and its actions; a
  count change uses ranged insert/remove notifications on Android, and a rebind
  of the visible range is a single `notifyItemRangeChanged`.
- Focus inside a recycled row is tracked by item, not by view. A blur caused by
  the row leaving the hierarchy parks that focus instead of clearing it; when
  the row is bound again the field regains focus (and the keyboard). A real
  user blur clears it. Android defers focus reports out of RecyclerView layout
  so a focus change cannot notify the adapter mid-layout.
- Both recyclers apply their updates outside the render lock: batch updates and
  their data-source callbacks can run synchronously, and those callbacks
  acquire the same state lock that produced the update.
- Android reports offsets from `KrabikScrollView` (coalesced to once per frame,
  pixels converted to points in `nativeOnScroll`).
- iOS reports offsets from a `UIScrollViewDelegate` implemented in Rust; the
  latest value is coalesced into one main-queue update, matching the other
  deferred events.
- Gallery demos: 1000 fixed rows (44-point, four-row buffer), 300
  variable-height rows, a 1000-row recycled list with a per-row button and
  bump/shrink controls, a 300-row variable-height recycled list, and a
  200-row recycled form whose focused field survives a rebind and a round trip
  through the recycler.

Covered by Rust tests (window maths, spacer geometry, row-id stability,
rebuild throttling, variable-height convergence, focus pinning, row-root
identity, revision stamping, revision cache reuse and prefix patching) and
instrumented tests that scroll the windowed demo and assert the materialized
row count stays bounded, plus the recycled demos (bounded attached rows,
late-row scrolling, row action dispatch, state changes reaching visible rows,
shrinking the list, variable-height holders, focus retention and real-blur
clearing) on both Android and iOS.

A focused field drops the keyboard while its row is off-screen and regains it
when the row returns; the runtime does not keep an off-screen cell attached.

### 3. Expand Native Widget Set ✅

All core widgets are implemented on Android and iOS.

| Rust component | Android renderer | Platform widget |
|---|---|---|
| `Text` | [`update_text()`](rust/src/android.rs) | `TextView` |
| `Button` | [`configure_button()`](rust/src/android.rs) | `Button` |
| `TextField` | [`update_text_field()`](rust/src/android.rs) | Custom `KrabikTextInput` (EditText) |
| `Switch` | [`update_switch()`](rust/src/android.rs) | Custom `KrabikSwitch` (Material 3 `MaterialSwitch`) |
| `Checkbox` | [`update_check()`](rust/src/android.rs) | Custom `KrabikCheckBox` (`CheckBox`) |
| `RadioButton` | [`update_check()`](rust/src/android.rs) | Custom `KrabikRadioButton` (`RadioButton`) |
| `RadioGroup` | [`update_radio_group()`](rust/src/android.rs) | Custom `KrabikRadioGroup` (`RadioGroup`) |
| `Slider` | [`update_slider()`](rust/src/android.rs) | Custom `KrabikSeekBar` (`SeekBar`) |
| `ProgressIndicator` | [`update_progress()`](rust/src/android.rs) | `ProgressBar` (horizontal) |
| `ProgressIndicator::indeterminate()` | [`update_spinner()`](rust/src/android.rs) | Circular `ProgressBar` |
| `DatePicker` (date/time/date-time) | [`update_date_picker()`](rust/src/android.rs) | Custom `KrabikDatePicker` (`DatePickerDialog`, `TimePickerDialog`, inline `DatePicker`/`TimePicker`) |
| `TabBar` | [`update_tab_bar()`](rust/src/android.rs) | Custom `KrabikTabBar` (horizontal `LinearLayout`) |
| `Pager` | [`update_pager()`](rust/src/android.rs) | Custom `KrabikPager` (`FrameLayout` + `OverScroller`) |
| `TabsView` | [`TabsView`](rust/src/ui.rs) | `TabBar` + `Pager` composition |
| Host bottom navigation | [`sync_chrome()`](rust/src/android.rs) | Material `BottomNavigationView` |
| Host toolbar | [`sync_chrome()`](rust/src/android.rs) | Framework `Toolbar` with menu/custom action views |
| `Image` | [`update_image()`](rust/src/android.rs) | `ImageView` (assets + URLs) |
| `ScrollView` | [`create_scroll()`](rust/src/android.rs) | Custom scroll container (vertical + horizontal) |

iOS renders the controls as `UIButton` with SF Symbol images (checkbox and
radio), `UISlider`, `UIProgressView`, and `UIActivityIndicatorView` for the
spinner. Checkbox and radio buttons dispatch the same `Toggled` event as a
switch; a slider dispatches `ValueChanged`; a radio group dispatches
`Selected { index }`; a tab bar dispatches the same event from
`UISegmentedControl` on iOS. Standalone radio buttons remain independent
controls, while `RadioGroup` owns mutual exclusion (`UIStackView` on iOS, native
`RadioGroup` on Android).

Sliders accept an optional `step`; the runtime quantizes values centrally, so
both platforms report the same multiples to the application.

Full `Style` system (applied via [`apply_style()`](rust/src/android.rs)):
- Background color & linear gradients
- Corner radius & per-corner radii
- Border (width + color)
- Opacity
- Elevation (shadow)
- Enabled / disabled
- Accessibility label

Additional capabilities:
- Text alignment, max lines and ellipsis
- Multiline, secure and keyboard-configured inputs
- Submit and focus events for inputs
- Aspect-ratio sizing
- Stepped sliders and indeterminate spinners
- Controls demo with switches, checks, a radio group, continuous and stepped sliders, a progress bar and a spinner, covered by `ControlsTest` on Android and `testControls` on iOS

### 4. Optimize JNI Performance ✅

**Class/method ID caching ✅**

Every property update used to resolve its class and method by name
(`FindClass` + `GetMethodID`) before the call, so a single frame paid hundreds
of JNI table lookups. [`android/handles.rs`](rust/src/android/handles.rs) now
resolves every class, method, field and constructor once, in `nativeCreate`
(where the app's class loader is current), and holds global references to the
declaring classes so the IDs stay valid for the process lifetime. The render
paths call through small typed wrappers that keep the previous exception
checks.

Measured on the `Pixel_10` emulator (API 37.1, arm64) with a temporary timer
around `AndroidState::render`, 60 taps of the Counter demo's "Add one" button:

| | median | mean | min |
|---|---|---|---|
| before | 546 µs | 1009 µs | 447 µs |
| cached handles | 396 µs | 770 µs | 339 µs |

**One call per frame update ✅**

A layout update used to cost four crossings per node: `setX`, `setY`, a new
`FrameLayout.LayoutParams` allocation and `setLayoutParams`. `RustRootView`
now exposes `applyFrame(view, x, y, width, height)`; the Kotlin side mutates
the existing params, reassigns them only when the size changed, and updates
the translation. A pure move no longer allocates or schedules a layout pass.

Measured on the `Pixel_10` emulator (API 37.1, arm64) with a temporary timer
around the operation loop, forcing a full re-layout by alternating the
viewport width (about 12 layout operations per frame):

| | median | mean | p90 |
|---|---|---|---|
| four calls per node | 372 µs | 568 µs | 1008 µs |
| `applyFrame` | 348 µs | 428 µs | 706 µs |

**Batched operations ✅**

`RustRootView.applyLayouts(ids, frames)` applies a whole frame of layout
updates with one crossing: two primitive arrays plus a registry of node ids to
views. Rust registers a view when it creates it and unregisters it when it
removes it; Kotlin keeps weak references, so a missed unregister can never keep
a detached view alive. The per-node `applyFrame` call stays for reparenting,
which moves exactly one view.

Applying operations is only ~0.35 ms of a ~2.6 ms full render on the demo
screens, so the end-to-end gain is small there. The batch API is about the
shape of the cost: it no longer grows with the number of nodes, which is what
matters for large lists.

### 5. Type-Safe State Management & Event Dispatch ✅

Events are typed in `rust/src/app.rs`:

```rust
pub enum Event<'a> {
    Click { action: &'a str },
    TextChanged { action: &'a str, value: &'a str },
    Submitted { action: &'a str },
    FocusChanged { action: &'a str, focused: bool },
    Toggled { action: &'a str, checked: bool },
    ValueChanged { action: &'a str, value: f32 },
    Selected { action: &'a str, index: usize },
}
```

Unidirectional data flow: `view(state) → handle(event) → render()` is the loop.
`App::handle()` returns `bool` to signal whether the UI should re-render.

Actions are `Cow<'static, str>` in the props, so builders accept both
`&'static str` and runtime-built `String`s — e.g.
`Button::new("Delete").action(format!("note:delete:{index}"))` for a row in a
list. Events borrow the action for the duration of the `handle` call, so the
trait signature is unchanged and static actions stay allocation-free. The
[`example/`](example/) checklist uses this for per-note delete buttons.

Widget keys are `Cow<'static, str>`, so a component can be keyed with a
runtime string (for example an item id in a list) as well as a static one.
Keys must be unique among siblings; a debug build asserts it, because two
siblings with the same key would hash to the same node identifier.

### 6. Restructure: typed messages, shared session, one module per widget ✅

- **Typed messages and components.** `Component { type Msg; update; view }` replaces string
  actions and `App::handle`. Widgets carry the message to send (`on_click`, `on_change`, …),
  `Widget::map` composes child components, and `App::back` returns the message for the system
  back action.
- **One list of widgets.** `enum LeafWidget` is shared by the description and the node tree and
  matched exhaustively everywhere, including both platform renderers. `widgets/<name>.rs` holds
  a widget's properties, builder and intrinsic size.
- **One session.** `host/` holds the session and the event resolver shared by Android and iOS
  behind a small `Platform` trait, unit-tested with a fake platform.
- **Renderers split into modules.** `android/` and `ios/` replace two files of 2,600 and 3,600
  lines.
- **Shells exist once.** `shared/android` is an Android library (`dev.krabik.ui`), `shared/ios`
  the Swift host; each app is `android/` + `ios/` + `rust/`. The gallery is the `harness/` app
  and the library ships no application.
- **Android.** Updates reach every widget (RadioGroup, TabBar, Pager, DatePicker and Spinner
  used to ignore changes after creation); rotation resizes instead of recreating; back is
  predictive at the root; the app draws edge to edge.
- **Native chrome.** System alert, content-sized bottom sheet, host-level bottom navigation.

### 7. Follow-ups: cheap renders, macros, dark theme, Scaffold ✅

- **Unchanged renders are cheap.** A rebuilt tree equal to the current one skips layout and
  emits nothing; a recycled row does the same against the tree it showed last.
- **Each widget owns its platform code.** `create` sits next to `update` in every
  `android/widgets` and `ios/widgets` module, with the widget's cached JNI handles; the Kotlin
  host controller is called through cached method ids.
- **Proc macros.** `#[derive(Widget)]` generates a widget's builder, `widgets!` declares the
  `LeafWidget` enum from one table, and `view!` lets an app write a tree declaratively.
- **Dark theme.** `Color` carries a light and a dark value, resolved by the engine. Android
  themes are DayNight and the application survives the activity recreation a theme switch
  causes; iOS repaints on an appearance change.
- **Scaffold.** `App::screen` returns a `Scaffold`: app bar, body, bottom navigation, floating
  action button, navigation drawer and snackbar. `Navigation` is a list of routes.
- **Tests and builds.** A rotation test, appearance tests on both platforms, shared Android test
  helpers, iOS device builds, and CI jobs for the UI suites.

### 8. State, navigation and background work ✅

- **Controls follow state.** A control the user changed is updated from the state after its
  event even when the description is unchanged, also inside recycled rows and for the bottom
  navigation bar. Rows of a recycled list no longer share ids.
- **Navigation.** `Navigation::on_back` names the back message; the iOS swipe-back gesture
  works; `App::scaffold` gives a single-screen app native chrome; a repeated route key is
  refused.
- **Background work.** `update` returns a `Command` that runs off the UI thread and reports
  back as a message; `App::subscriptions` declares timers, which pause in the background. Work
  started before an Android activity is recreated delivers to the activity that replaces it.
- **Logging.** Problems the framework can continue from go to logcat on Android
  (`adb logcat -s krabik`).
- **Safety nets.** Cross-language constants are compared by a Rust test; a new chrome field
  must be handled by both controllers to compile; a failed JNI lookup is named in logcat and
  stops the app; the derive finds colours in `Option`, `Vec` and qualified paths; duplicate list
  keys are caught; iOS creation and update share one function; row binding is one shared,
  host-tested `RowBinder`.
- **Build.** A change in the macro crate rebuilds the Android library; debug and release
  libraries are packaged from separate folders; `jni` is an Android-only dependency of the
  framework; the Kotlin library ships keep rules for minified builds.
- **Parity and behaviour.** iOS: the back button shows `back_title`, tab-bar labels take their
  size, weight and colour, corners can have different radii, and a sheet follows its content's
  height. Android: an alert with more than three buttons lists all of them. Both: a disabled
  container disables what is in it, a labelled or animated container gets a view, a list is
  windowed for its own height, a list whose content is replaced scrolls back to the top, and
  `Snackbar::id` lets the same message be shown again.

### 9. Gaps an application rewrite found ✅

The list in [MISSING.md](MISSING.md), closed one at a time.

- **Startup work.** `App::init` returns the command an application starts with. It runs once
  for an instance, before the first render, and not again when an Android activity is recreated.
- **Tappable boxes.** `Container` is a box around its content that always has a native view;
  `.on_tap(msg)` makes the whole of it react, while a control inside keeps its own taps. Android
  shows the theme's press ripple. iOS shows no press highlight yet.
- **Language and appearance.** `App::environment_changed` tells the application the device's
  language (a BCP 47 tag) and whether the screen is light or dark, before the first render and
  when either changes, so strings kept in Rust can follow the language without a restart.
- **A light or dark app.** `App::theme` returns light and dark palettes and a `ThemeMode`
  (`System`, `Light` or `Dark`); the colours
  Rust paints and the native bars, alerts and sheets follow. `KrabikActivity` is an
  `AppCompatActivity` for this. On Android a cold start shows the device's appearance until the
  application has said what it wants.
- **Pull to refresh.** `ScrollView` (vertical) and `List` take `.on_refresh(msg)` and
  `.refreshing(bool)`: `SwipeRefreshLayout` on Android, `UIRefreshControl` on iOS. On iOS a
  spinner the application starts itself, without a pull, stays above the top edge until the user
  scrolls there.
- **Stack.** `Stack` puts its children on top of each other, sized to the largest; it is a
  one-cell grid in Taffy.
- **SVG assets.** An `.svg` asset is drawn by `resvg` in Rust at the size of its view, behind the
  cargo feature `svg`. Filters work; text and remote SVGs do not.
- **Blur: tried, not kept.** A `.blur(radius)` style was prototyped and removed; the platforms
  cannot draw the same thing ([decision 12](docs/design/decisions.md)). Illustration blur is an
  SVG filter.

- **Hot reload.** Behind the cargo feature `hot-reload`: a rebuilt app library adopts the
  running application value and the session continues with its code. `krabik watch`
  builds and delivers it. Tried on the Android emulator (about 3 s) and the iOS simulator
  (about 1 s) with `example-todo-minimal`; limits and open items are in
  [docs/design/hot-reload.md](docs/design/hot-reload.md).
- **Projects from the CLI.** `krabik create <name> --with-dsl` writes an app's crate and its
  Android and iOS shells (a counter, with hot reload enabled), and `krabik run` builds, installs
  and starts such an app on the emulator or the simulator. Tried end to end with a new project
  on both. The template is `packages/krabik-cli/src/dsl.rs`; the Android boilerplate is copied
  from `example-todo-minimal/android`, which therefore has to stay where it is.

### 10. Text styling ✅

The first item of the comparison with Flutter in [MISSING.md](MISSING.md).

- **Weights.** `FontWeight` has the nine weights from `Thin` to `Black`; `.weight(...)` is on
  every widget that shows text, next to `.bold()`. Controls that only know regular and bold
  (`RadioGroup`, `TabBar`, `DatePicker` on Android) show semi-bold and heavier as bold.
- **Italic, underline, strikethrough, letter spacing, line height** on `Text`. A line height
  applies to every line, the first and the last and a single one too: Android uses a
  `LineHeightSpan` for that, iOS a paragraph style with a baseline offset.
- **Spans.** `Text::rich([Span::new("…").bold(), …])` is one native view with a spanned or
  attributed string. A span sets what differs from the text: size, colour, weight, italic,
  decorations, font.
- **Fonts from a file.** `Font::asset("Name.ttf")` on `Text`, `Button` and `Span`, from the
  place an image asset is in. One file is one face; weight and italic are not applied on top. A
  missing file falls back to the system font and is logged once.
- **The system text size on iOS.** The Swift host reports the factor of the user's setting, and
  the engine scales every text size in the tree by it, so a change arrives as ordinary updates.
  Android already followed it through `sp`.
- **One path for measuring and drawing.** Both platforms set a text through one function that
  the measurer and the renderer share, and the cache key of a measurement is built in one place
  (`TextProps::measure_key`), with a test that every size-changing property changes it.

Checked on the Android emulator and the iOS simulator with the showcase's Text page, one Espresso
test and one XCUITest (`textStylesAreMeasuredForWhatIsDrawn`), and by changing the simulator's
text size while the app ran.

Known limits: italics have two weights on iOS (regular and bold); before Android 9 there are
only regular and bold, and a span cannot have a font file of its own; on iOS before 16.4 a text
with a line height sits slightly low in its line; the application cannot read the text scale or
keep one text out of it.

### 11. The missing widgets ✅

The widgets Flutter has and this framework did not, from the list in
[MISSING.md](MISSING.md). Built in phases; each was checked on the Android emulator and the iOS
simulator, by hand and with a UI test per page of the showcase, before the next began.

1. **Layout additions.** `Wrap` (a row with a `wrap` flag, no new node kind), `.positioned(Inset)`
   for a child of a `Stack`, `.min_width`/`.max_width`/`.min_height`/`.max_height`, and
   `Justify::SpaceAround`/`SpaceEvenly`. All four are Taffy's own features, mapped in
   `engine/layout.rs`.
2. **Long press.** `Container::on_long_press`, a `NodeEvent::LongPress`, an
   `OnLongClickListener` on Android and a `UILongPressGestureRecognizer` on iOS.
3. **Icons in content.** `Image::icon(Icon)` with `.tint` and `.size`: a drawable resource on
   Android, an SF Symbol or a catalog image on iOS. Nine icons ship with the framework
   (`Icon::add()` and the others).
4. **Widgets assembled from containers**, with no native code: `Divider`, `Card`, `ListTile`,
   `Avatar`, `Badge`, `Chip`, `IconButton`, `Button::filled`/`outlined`, `ExpansionTile`,
   `Stepper`, `NumberStepper`, `SearchBar`, `Autocomplete`, `Grid`. A `Grid` is a `List` whose
   rows are lines of equally wide cells, so recycling works unchanged.
5. **Android lets children overflow.** A badge lies partly outside its icon, and Android clipped
   it where iOS did not. The framework's containers no longer clip their children's content
   (`KrabikViews.letChildrenOverflow`), and scroll views, recyclers and pagers clip themselves
   instead (`clipToOwnBounds`), which Android otherwise leaves to the parent.

6. **Menus.** `Menu` is a list of lines with a message each. A container opens one on a tap
   (`Container::menu`) or on a long press (`Container::context_menu`): a `PopupMenu` anchored to
   the view on Android; on iOS a clear `UIButton` over the container with
   `showsMenuAsPrimaryAction`, or a `UIContextMenuInteraction`. A pick is reported as
   `NodeEvent::Select`, and an index the current menu does not have is dropped. `MenuButton` and
   `Dropdown` are containers with a menu.
7. **A "more" menu on the app bar.** `AppBar::menu_item`. Such an action is an ordinary action
   with a flag, so a pick travels the path of a tap; the platforms get one bit per action.
8. **`SegmentedControl`**, assembled from containers, and **tooltips**: `.tooltip(text)` on any
   widget, `TooltipCompat` on Android and a label shown by a long press on iOS.

9. **`RangeSlider`.** Material's `RangeSlider` on Android; on iOS, which has none, a two-thumb
   `UIControl` written in Swift (`shared/ios/KrabikRangeSlider.swift`) that Rust finds by its
   Objective-C name. Both work between 0 and 1; Rust maps and snaps the values.
10. **Copyable text.** `Text::selectable()`: `setTextIsSelectable` on Android; on iOS the label
    stays a label, so it is measured as every other text, and a long press offers "Copy".
11. **Native views from the application.** `NativeView::new(name)` with string properties and
    string events; `KrabikNativeViews.register` on each platform. The web view and the video
    player are plugins (`plugins/krabik-webview`, `plugins/krabik-video`), not part of the
    framework. Decisions 1 and 4 say what this changes.

12. **List gestures**, for recycled lists. `List::on_dismiss` (swipe a row away),
    `List::on_reorder` (hold and drag) and `List::sticky_header` (section headers that stay at
    the top). Android: an `ItemTouchHelper`, and an `ItemDecoration` that draws the header from
    a holder of its own. iOS: a pan and a long-press recognizer on the collection view with its
    interactive movement, and a cell of the list's kind kept at the top while scrolling. The
    list is the application's state: after either gesture the rows are bound again from it, so
    a row the application kept comes back.

Known limits: a button cannot show an icon inside the native `Button` (use `IconButton` with
`.text(..)`); the suggestions of an `Autocomplete` do not float; a dimmed `NumberStepper` button
is not announced as a disabled button; a grid has no staggered layout and no span for single
cells; a menu has no sub-menus, separators or disabled lines; on iOS a container with a tap
menu covers the controls inside it, so it should hold only texts and icons; on iOS a
selectable text is copied whole, a part of it cannot be selected; a map and a camera preview
are not built in, an application embeds them itself; a windowed list ignores the three list
gestures; a pinned header is a picture of its row and does not react to touches; nothing is
shown behind a row while it is swiped.


Not built: the collapsing app bar. See "A collapsing app bar" under Remaining.

---

## Remaining ❌

### A collapsing app bar ❌

Flutter's `SliverAppBar`, a large title that shrinks as the content scrolls, is the one widget of
the list in [MISSING.md](MISSING.md) that was not built. Both shells pin a screen's content
*below* the bar: `KrabikActivity` stacks toolbar and content in a `LinearLayout`, and the iOS
host view is constrained to the safe area. A bar that changes height while the content scrolls
would therefore resize the Rust host on every frame, run the layout again each time and move
the list under the finger.

What it needs:

- **iOS:** the screen's scroll view has to extend under the navigation bar and take its inset
  from UIKit (`setContentScrollView(_:for:)`, `prefersLargeTitles`), which means the host view
  can no longer simply be pinned to the safe area, and Rust has to know which node is the
  screen's scroll view.
- **Android:** the activity's layout becomes a `CoordinatorLayout` with an `AppBarLayout` and a
  `CollapsingToolbarLayout`, the content gets the scrolling behaviour, and the framework's
  scroll view and recycler take part in nested scrolling. The inset handling in
  `KrabikActivity` is written for the current stack and changes with it.

Both change every screen of every application, so this is a piece of work of its own with its
own regression run, not an addition.

### Run the CI workflow for the first time ❌

[`ci.yml`](../../.github/workflows/ci.yml) has jobs for the Rust checks, the Android and iOS
builds, a device-target build, and the Espresso and XCUITest suites on an emulator and a
simulator. None of it has run on a runner: every command was only run locally in the same form.
Push the branch to GitHub and expect to adjust SDK package names, action versions or simulator
names on the first run. The UI suites sleep in places and may need longer timeouts on a slower
machine.

### Run on a physical iPhone ❌

The iOS projects build and link for a device (`aarch64-apple-ios`), but that was only checked
without signing. Put `DEVELOPMENT_TEAM = <team id>` in an app's `ios/Local.xcconfig` and run it.

### Publish the framework ❌

An app made with `krabik create --with-dsl` refers to a krabik checkout by absolute path, in
four files (`rust/Cargo.toml`, `android/settings.gradle.kts`, `ios/project.yml`,
`ios/Sources/Bridging.h`). It builds only on a machine that has the checkout there. The crate,
the Kotlin library and the Swift host need a published form (crates.io or a git dependency, a
Maven artifact, a Swift package or files copied into the project) before a project can be
shared.

### The CLI for krabik-ui-dsl projects: what is left ❌

- `krabik release` refuses such a project; a release is built with Gradle or Xcode.
- A created project has no UI test targets (no `androidTest` setup, no `UITests` target).
- `krabik watch` does not learn that the app refused a library; see
  [docs/design/hot-reload.md](docs/design/hot-reload.md).
- With `cargo install --git`, the default framework path is a checkout in cargo's cache; such
  an install has to pass `--dsl-path`.

### Make the iOS showcase suite faster ❌

`example/ios/UITests` takes about 15 minutes for 12 tests. Every test relaunches the app, and
the `open` helper swipes to the top of the catalogue eight times before scrolling down to a
page. Giving the tests a direct way to a page (a launch argument that sets the starting stack,
or a search field on the catalogue) would bring it down to a few minutes. The Android suite has
the same shape, with 18 tests.

### Background work: what the first version leaves out ❌

`Command` and `Subscription` cover the common cases. Not there yet, in rough order of how soon
an app will want them:

- **Cancellation.** A command cannot be stopped; its result arrives and `update` decides
  whether it still matters.
- **A failure channel.** A panic in a command's closure ends its thread and nothing is sent, so
  the state can stay "loading". Apps put a `Result` in the message; the framework could catch
  the panic and report it.
- **A thread pool or a limit.** Every command gets its own thread.
- **Subscriptions other than timers.** `Subscription::every` is the only kind; app lifecycle
  (foreground, background) and connectivity would fit the same shape.
- **iOS does not keep the application across a scene's destruction**, so work that outlives its
  session only matters on Android today.

---

## Future backlog (not yet started)

### Rendering & UX

- Continuous focus for recycled rows: today the field regains focus when its
  row is bound again. Keeping the focused holder attached off-screen would need
  a custom Android `LayoutManager`; iOS has no native collection-view
  equivalent and would need a separate container.
- Keep a row's scroll position and focus through a screen swap at the same
  tree position where possible.

### Widgets

- Native tab containers: per-tab navigation stacks and retention, beyond the
  current `TabBar`/`Tabs` composition.
- DatePicker seconds, timezone pickers and non-clamping disabled dates.

### Next widgets, in order of what they unlock

What Flutter-style apps still build by hand. Lists (sticky headers, dismiss, reorder, refresh),
multiline fields, tooltips, long press, date/time pickers, the pager and chips already exist and
are not repeated here.

1. ~~**Gestures**~~ ✅ `Container::on_double_tap`, `on_drag` (with `drag_axis`) and `on_pinch`
   (scale and rotation), with the `Drag`, `Pinch` and `GesturePhase` types; UIKit recognizers on
   iOS, `KrabikGestures` (a touch listener) on Android; the showcase's "Gestures" page with an
   XCUITest (`testContainerGestures`) and an Espresso test (`GesturesTest`). Left: a transform
   style (`rotation`, `scale`, `translation`) so a pinched or dragged view turns and scales
   itself instead of being re-laid out each step; coalescing drag steps if a heavy screen
   cannot keep up.
2. **Canvas / CustomPaint.** Paths, shapes and text drawn in Rust, with the SVG renderer
   (`rust/src/svg.rs`) that already draws assets. Charts, sparklines, gauges, signature pads
   without a plugin. Possibly little more than an SVG built in code, drawn at the widget's size.
3. **Loading placeholder** (skeleton / shimmer). Grey blocks with a moving sheen while data
   loads. Assembled from `Container` and the implicit animations; no native code.
4. **Inline banner / alert.** Icon, message, optional action and close, in info, warning and
   error styles (Material's `MaterialBanner`, iOS inline notices). Assembled from containers,
   like `ListTile`.
5. **Form helpers.** A field wrapper with a label, helper text, an error message and a
   "required" marker around `TextField`, `Dropdown` and `DatePicker`.
6. **Image zoom / photo viewer.** Pinch and double tap to zoom: `UIScrollView` zooming on iOS,
   a scale gesture on Android. Depends on 1, or is a native widget of its own.
7. **Plugins rather than core widgets**, next to `krabik-webview` and `krabik-video`: a map view
   (MapKit / Google Maps), a camera / QR scanner, a colour picker (`UIColorWell` on iOS; Android
   has no system one).
8. **Smaller Flutter-parity items.**
   - `ListTile`: selected and disabled states, dense, three lines, a widget as title/subtitle,
     tile/text/icon colours, `on_long_press`.
   - `ToggleButtons`: a multi-select row, which `SegmentedControl` is not.
   - Avatar groups (overlapping `Avatar`s).
   - A carousel: `Pager` with the next page peeking in.

### Lists & scaling

- Automatic item fingerprint, so `List::revision` becomes optional for large
  lists; unversioned lists are currently fully re-keyed on every build.
- Incremental or estimated prefix sums (for example a Fenwick tree) if
  tens of thousands of mixed-height rows become a target.
- RecyclerView: payload-based partial row updates instead of a full
  `notifyItemRangeChanged` of the visible range on every render.

### Platform-specific extensions

- Expose platform-only capabilities without leaking them into the shared DSL
  (for example Android ripple/press states, iOS SF Symbols or blur effects).

## Known rough edges

What is left of the list that was made while the documentation was written, plus what the work
since then turned up. None is a crash; each is a place where behaviour is surprising or one
platform does less than the other.

### Behaviour

- **A disabled container does not reach recycled rows.** `enabled(false)` is passed down while
  the tree is built; the rows of a recycled list are built on demand outside it.
- **A list is windowed for the whole screen on its first render**, because its own height is
  only known after layout. From the second render on it materializes only its own rows.
- **A holder given another item gets new views.** Row ids are derived from the item, so a
  recycled list reuses a holder's views only when the same item is bound again (which every
  render does for the visible rows), not while scrolling to new items.
- **A control with no handler keeps what the user did.** The "control follows state" rule
  applies when the control reports to the application; a switch without `on_toggle` is left
  as the user set it.
- **A timer is not exact.** `Subscription::every` sleeps for the interval between ticks and a
  tick waits for the UI thread; compute elapsed time from a stored start instead of counting.

- **A view added to a stack later lies on top.** Native views are added in the order they are
  created, so a child of a `Stack` that appears after its siblings (an `if` around the backdrop,
  for example) covers them until the stack is rebuilt. Give such a stack a `key` that changes
  with the condition.
- **An SVG is drawn on the main thread on iOS**, when its view gets a size. Android draws it on
  a background thread. A very complex drawing can delay a frame.

### One platform does less

- iOS: the date picker ignores text size, colour and weight (`UIDatePicker` has no API for
  them); a view with a border or a shadow shows one radius on all its rounded corners; the alert
  has no `cancelable` option (a UIKit alert cannot be dismissed by tapping outside).
- iOS: the swipe-back gesture is not offered on the first screen of a stack, and a mask for
  per-corner radii is not animated with the view's frame.
- Android: `sheet_resized` is ignored, on the assumption that the Material bottom sheet follows
  its content; that was checked with the showcase's growing sheet only.

### Safety nets that are missing

- A type alias for `Color` or `Handler` is invisible to `#[derive(Widget)]`, which matches types
  by the name as written.
- A `match` on widgets is exhaustive, but a new variant can still be added to an arm that does
  nothing.
- The chrome event codes and the transition duration are compared across Rust, Kotlin, Swift and
  the C header by a Rust test that reads those files; nothing generates them from one source.

### Tests

- Two Android showcase tests (`catalogsNewControls`, `rotationKeepsTheActivityTheStackAndTheState`)
  assert that a view is on screen at a position that only holds on the emulator they were
  written on. They fail on a shorter screen (seen on a Galaxy S24 AVD, API 37).
- On the same AVD five of the ten harness tests fail for the same kind of reason: four list and
  recycler tests in a `scrollTo` towards a gallery entry, and the slider test in `ControlsTest`.
  The iOS suites pass.

### Build

- The default ABI is the host's only: pass `-PkrabikAbis=...` for a release meant for phones.
- The app crates still depend on `jni` on every platform, because their Android entry point is
  not behind a `cfg`. The framework itself only does on Android.
- Minified builds were checked by hand on the showcase; the instrumented suites cannot run
  against a minified app. Resource shrinking would remove drawables that Rust names as icons.
- A stale `app/src/main/jniLibs` from before the per-variant folders is still packaged if it
  exists; delete it once (it is ignored by git, so `git status` does not show it).

## Nice-to-haves

- A drawer menu button on Android and iOS only appears on a root screen; a pushed screen keeps
  its back button and opens the drawer by a swipe (Android) or from the app's own button.
- Creating a widget's native view is still one exhaustive `match` per platform, in
  `android/widgets/mod.rs` and `ios/widgets/mod.rs`.
- A screen's description is rebuilt after every message. Unchanged output is cheap to apply, but
  building it still allocates; very large non-list screens would benefit from memoising subtrees.
- `List::revision` is manual. Losing the cached prefix by accident is safe but slow; a debug
  warning when a very large list has no revision would catch it.
- Benchmark fixtures for large lists (10k+ rows) so prefix/key regressions show up in CI rather
  than in a demo.
- Document the recycled-row focus rules (restore on rebind, real blur clears) in the guide, not
  only the gallery demo and the API docs.
