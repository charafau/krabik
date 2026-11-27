# AGENTS.md

`tester` is a krabik-ui-dsl app: the UI is written in Rust and drawn with
native Android and iOS widgets.

- `rust/`: the app crate, where all app code goes (`rust/src/lib.rs`).
- The colors are the `LIGHT` and `DARK` palettes in `rust/src/theme.rs`.
  `App::theme` in `lib.rs` puts them in a `Theme` with a `ThemeMode`
  (`System`, `Light`, `Dark`); the framework's default colors and the native
  chrome follow it.
  Use its roles by name (`Color::PRIMARY`) rather than fixed values. The
  same palette is in `android/app/src/main/res/values/colors.xml` with the
  themes in `values/` and `values-night/` (Android, for what shows before
  Rust and for dialogs) and `ios/Sources/Assets.xcassets` (the iOS accent
  color): change them together.
- `android/`, `ios/`: thin platform shells. Leave them alone unless a task is
  about the platform project itself.
- The framework is the local checkout at `/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl`; its documentation is in
  `/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs`.

Keep the entry points in `rust/src/lib.rs` under these names, the shells call
them: `tester_install` (iOS), `Java_com_example_tester_AppBridge_install` (Android), and the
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

# Writing a krabik-ui-dsl app: a guide for coding agents

This page is for LLMs and other coding agents that write or change an app
built with krabik-ui-dsl. It states the rules that the compiler does not
explain well and points to the full docs. Read it before writing code.

**Never invent an API.** If you have not seen a type or method here or in the
[reference](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/reference/README.md), look it up there (or `grep` the
framework's [`rust/src/widgets/`](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/rust/src/widgets/)) before using it. Things the framework does
not have yet are listed at the end of this page.

## The model

An app is an Elm-style component: state in a struct, events as values of your
own message enum, and a `view` rebuilt from the state after every message.
Only what changed is applied to the native views.

```rust,ignore
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::*; // every widget and style type, plus Widget and Handler

#[derive(Clone, Debug, PartialEq)]
pub enum Msg { Increment, Name(String) }

pub struct Counter { count: i64, name: String }

impl Component for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Increment => self.count += 1,
            Msg::Name(name) => self.name = name,
        }
        Command::none()
    }

    fn view(&self) -> Widget<Msg> {
        Column::new()
            .padding(24)
            .spacing(12)
            .child(Text::new(format!("{}: {}", self.name, self.count)).size(22))
            .child(TextField::new(&self.name).on_change(Msg::Name))
            .child(Button::new("+1").on_click(Msg::Increment))
            .into()
    }
}

impl App for Counter {} // every App hook has a default
```

- **Messages** derive `Clone, Debug, PartialEq`. A message given to a handler
  (`on_click(Msg::X)`) must be `Clone + Send + Sync + 'static`; commands need
  `Send`. No `Rc`/`RefCell` inside messages.
- **`update` runs on the UI thread and must not block.** Slow work goes into a
  `Command` (below).
- **Controls are controlled.** `TextField::new(value)`, `Switch::new(on)`,
  `Checkbox::new(label, checked)` show exactly what you pass; store the new
  value in `update` from `on_change` / `on_toggle`.
- **Child components**: a child has its own `Msg`; wrap it in a parent variant
  and forward with `child.view().map(Msg::Child)` and
  `child.update(m).map(Msg::Child)`. Put specific match arms before the
  forwarding arm.

### App hooks (`impl App for MyApp { ... }`, all optional)

| Hook | Use |
|---|---|
| `init(&mut self) -> Command<Msg>` | startup work |
| `navigation(&self) -> Option<Navigation<Msg>>` | a native screen stack; when `Some`, `view()` is **not** shown |
| `screen(&self, key: &str) -> Option<Widget<Msg>>` | the widget for each route key |
| `dialog(&self) -> Option<Dialog<Msg>>` | an alert, shown while `Some` |
| `sheet(&self) -> Option<BottomSheet<Msg>>` | a bottom sheet, shown while `Some` |
| `back(&self) -> Option<Msg>` | handle the system back |
| `subscriptions(&self) -> Vec<Subscription<Msg>>` | timers and plugin streams |
| `theme(&self) -> Theme` | `Theme::new(light, dark).mode(ThemeMode::System / Light / Dark)`: the app's palettes and which one shows; the named colours and the native chrome follow it |
| `environment_changed(&self, &Environment) -> Option<Msg>` | locale or colour scheme changed |

## The app crate

A project made by `krabik create <name>` is `rust/` (the app),
`android/` and `ios/` (thin shells you rarely touch). The crate must keep:

```rust,ignore
impl MyApp {
    pub fn install() { set_app_factory(Self::new); }
}

// lets `krabik watch` swap in new code while keeping state
krabik_ui_dsl::hot_reload!(MyApp);

#[unsafe(no_mangle)]
pub extern "C" fn my_app_install() { MyApp::install(); }              // iOS

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_example_my_1app_AppBridge_install<'caller>( // Android
    _env: jni::EnvUnowned<'caller>,
    _this: jni::objects::JObject<'caller>,
) { MyApp::install(); }
```

Do not rename these exports: the shells call them by name. In a JNI name an
underscore inside a package segment is written `_1`. `rust/Cargo.toml` uses
`crate-type = ["staticlib", "cdylib"]`, depends on `krabik-ui-dsl` by path with
`features = ["hot-reload"]` (add `"svg"` for SVG assets) and has an empty
`[workspace]` table. Do not rename the `krabik-ui-dsl` dependency: the `view!`
macro refers to it by name.

A full small app: `example-todo-minimal/rust/src/lib.rs`. One using every
hook: `example/rust/src/lib.rs`.

## Widgets

Builders: `Widget::new(..)` then chained settings, and `.into()` to get a
`Widget<Msg>`. Lengths take integers or floats (`12` or `12.0`).

| Family | Widgets |
|---|---|
| Layout | `Column`, `Row`, `Container`, `Stack` (child `.positioned(Inset::new().top(8).right(8))`), `Wrap`, `Spacer`, `ScrollView::new()` / `ScrollView::horizontal()`, `List`, `Grid` |
| Text, images | `Text::new`, `Text::rich(spans)`, `Image::new(ImageSource::asset(..) / ImageSource::url(..))`, `Image::icon(Icon::add())` |
| Buttons | `Button::new`, `Button::filled`, `IconButton::new(icon, label)`, `Chip` |
| Inputs | `TextField`, `SearchBar`, `Autocomplete`, `Switch`, `Checkbox`, `RadioButton`, `RadioGroup`, `Slider`, `RangeSlider`, `NumberStepper`, `DatePicker`, `Dropdown`, `SegmentedControl` |
| Menus | `Menu`, `MenuButton`, `Container::menu` / `context_menu`, the `tooltip` modifier |
| Display | `Card`, `ListTile`, `Avatar`, `Badge`, `Divider`, `ProgressIndicator`, `ExpansionTile`, `Stepper` |
| Navigation | `TabBar`, `Tabs`, `Pager`, `TabsView` |
| Native | `NativeView`, plugin views (`Rating`, `WebView`, `VideoPlayer`) |

Each has a section in [the reference](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/reference/README.md) with its exact
settings.

**Common modifiers** ([modifiers](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/reference/modifiers.md)): `width`,
`height`, `width_percent`, `height_percent`, `min_*`/`max_*`, `aspect_ratio`,
`grow`, `padding`, `padding_each(EdgeInsets::symmetric(h, v))`, `margin`,
`spacing` (containers), `align_items(Align::Center)`,
`justify_content(Justify::SpaceBetween)`, `background`,
`gradient(Gradient::vertical(a, b))`, `corner_radius`, `border(w, color)`,
`opacity`, `elevation`, `animate(ms)`, `animate_enter`, `animate_exit`,
`enabled`, `accessibility_label`, `key`. Text widgets add `size`, `color`,
`bold`, `weight`. `List` and `Tabs` take no modifiers; `Grid` only `width`,
`height`, `padding`.

**Events**: buttons use `on_click(msg)`. `on_tap` exists only on `Container`,
`Card`, `Chip`, `IconButton`, `ListTile`; it is not a general modifier.
Gestures are on `Container`: `on_long_press`, `on_double_tap`,
`on_drag(|d: Drag| ..)` (with `drag_axis(Axis::..)`), `on_pinch(|p: Pinch| ..)`.
Value callbacks take a function: `on_change(Msg::Name)`,
`on_toggle(move |on| Msg::Set(id, on))`.

**Colours**: the app's theme is a light and a dark `Palette` (one ARGB
value per Material 3 role: `primary`, `on_primary`, `surface`,
`surface_container`, …) and a `ThemeMode`, returned from `App::theme`; a
created app has the palettes in `rust/src/theme.rs`. The named
colours stand for theme roles and are looked up in it: `Color::PRIMARY`,
`Color::ON_PRIMARY`, `Color::SURFACE_CONTAINER`, … and the older
`Color::TEXT`, `SECONDARY_TEXT`, `BACKGROUND`, `SURFACE`, `OUTLINE`, `ACCENT`.
Prefer them in views. `Color::adaptive(light_argb, dark_argb)` is a value of
its own that follows dark mode but not the theme, `Color::fixed(argb)`
neither. Define app colours as `const` values.

## The `view!` macro

Optional syntax for the same builder calls ([chapter](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/08-the-view-macro.md)):

- `Name(args, k: v, flag)` → `Name::new(args).k(v).flag()`. Constructor
  arguments first; a bare flag only after at least one `k: v`.
- `{ ... }` after a node adds each item with `.child()`.
- A lowercase call inside a block is plain Rust: `caption("x")`,
  `self.child.view().map(Msg::Child)`. A lowercase last path segment is called
  as written: `ScrollView::horizontal()`.
- `if`, `if let`, `for`, `match` work inside blocks; in a `match`, `{}` means
  nothing.
- Exactly one root. `Dialog`, `BottomSheet` and `AppBar` cannot be roots; build
  them with builders.
- A capitalised constant used as a child is read as a node (`FOOTER` becomes
  `FOOTER::new()`); call a function instead.

```rust,ignore
view! {
    Scaffold(app_bar: AppBar::new("Todo")) {
        Column(padding: 24, spacing: 12, width_percent: 1.0, height_percent: 1.0) {
            Row(spacing: 8, align_items: Align::Center) {
                TextField(self.draft.clone(), placeholder: "What needs doing?",
                          on_change: Msg::Draft, on_submit: Msg::Add, grow: 1.0)
                Button("Add", on_click: Msg::Add)
            }
            if rows.is_empty() { caption("Nothing here yet.") }
            List(rows, item_height: 56, key: |row| row.id.to_string(), row: todo_row, recycled)
        }
    }
}
```

## Lists

```rust,ignore
List::new(rows)                       // rows: Arc<Vec<Row>>
    .item_height(56)
    .key(|row| row.id.to_string())    // required, unique and stable
    .row(todo_row)                    // required: fn(&Row) -> Widget<Msg>
    .recycled()                       // native RecyclerView / UICollectionView
```

- Missing `key` or `row` panics at conversion.
- The `key` and `row` closures are `Send + Sync + 'static`: they cannot borrow
  `self`. Copy what a row needs into the item type.
- Keep items in an `Arc<Vec<T>>`; change with `Arc::make_mut`.
- A list fills the width and grows, so its parent needs a bounded height
  (`height_percent(1.0)` up the chain).
- `on_dismiss`, `on_reorder`, `sticky_header`, `row_transition` work only with
  `recycled()`. A swiped-away row comes back unless `update` removes the item.
- `enabled(false)` does not reach rows of a recycled list.

## Screens, chrome and presentation

```rust,ignore
use krabik_ui_dsl::navigation::{Navigation, Route, ScreenTransition};
use krabik_ui_dsl::presentation::{BottomSheet, Dialog};
use krabik_ui_dsl::scaffold::{AppBar, Fab, Scaffold, Snackbar};

fn navigation(&self) -> Option<Navigation<Msg>> {
    Some(Navigation::new(self.stack.iter().map(|k| Route::new(k.clone())))
        .on_back(Msg::Back))       // route keys must be unique
}
fn screen(&self, key: &str) -> Option<Widget<Msg>> {
    Some(Scaffold::new()
        .app_bar(AppBar::new("Detail").action("Save", Msg::Save))
        .floating_action_button(Fab::new("Add").icon(Icon::add()).on_click(Msg::Add))
        .snackbar(self.toast.as_ref().map(|t| Snackbar::new(t).on_dismiss(Msg::ToastGone)))
        .body(self.detail_view(key))
        .into())
}
fn dialog(&self) -> Option<Dialog<Msg>> {
    self.confirm_delete.then(|| Dialog::new("Delete?")
        .message("This cannot be undone.")
        .cancel("Cancel", Msg::CancelDelete)
        .destructive("Delete", Msg::Delete))
}
```

- Close a dialog or sheet by making the hook return `None` in `update`.
- A dialog must stay identical until its button's message arrives; the
  session asks for it again.
- `Scaffold` also takes `bottom_navigation(BottomNavigation::new([BottomNavItem::new(label, icon)]))`
  and `drawer(Drawer::new([..]))`. See tutorial
  [5](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/05-navigation-and-scaffold.md) and
  [6](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/06-dialogs-sheets-and-more-chrome.md).

## Background work and timers

- `Command::none()`, `Command::batch([..])`, `.map(Msg::Child)`.
- `Command::perform(|| Msg::Loaded(load()))`: blocking work on its own thread.
- `Command::future(fut)`: a minimal executor; tokio futures do not work there.
  For tokio or other runtimes use `Command::dispatcher(|d| { ...; d.send(msg) })`.
- A task that panics sends nothing: put a `Result` in the message.
- `Subscription::every("clock", Duration::from_secs(1), || Msg::Tick)` from
  `subscriptions()`. Subscriptions are matched by key after every message.
  Ticks are not exact: compute elapsed time from a stored start.

See [tutorial 11](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/11-background-work-and-timers.md).

## Plugins

- Add the plugin crate as a path dependency in `rust/Cargo.toml`.
- A call returns a command whose message gets `Result<T, PluginError>`, a
  stream is a `Subscription`, a view is a widget. Plugin views are never
  measured: always give them a `height` (and width if not stretched).
- Run `krabik plugin sync` after changing plugin dependencies (`krabik run`
  does it too). `PluginError::MissingPlugin` means it was not synced.
- Writing a plugin: [recipe](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/recipes/write-a-plugin.md).

## Testing

There is no tap/find API. Test the state machine:

- Call `app.update(Msg::..)` and assert on the state.
- Assert hook results: `app.navigation().unwrap().routes()[1].key`,
  `app.dialog().unwrap().is_cancelable()`, `app.update(app.back().unwrap())`.
- For view content, lay it out on the host:
  `Runtime::new(Box::new(ApproximateMeasure))`, `runtime.update(&widget, Size::new(390.0, 800.0))`,
  then walk `tree::preorder(runtime.tree())`.

Run `cargo test --manifest-path rust/Cargo.toml`, and check that the device
builds compile with `cargo clippy --manifest-path rust/Cargo.toml --target aarch64-linux-android`
and `--target aarch64-apple-ios-sim` (a host build skips platform code). See
[tutorial 9](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/09-testing.md) and [write tests](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/recipes/write-tests.md).

## Running

- `krabik run` / `krabik run --platform ios`: build, install, start.
- `krabik watch` (`--platform ios`): hot reload keeping state. Changing the
  shape of the app struct or `Msg` needs a restart.

## Not available (do not invent)

From [MISSING.md](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/MISSING.md): key-value storage and state restoration;
screen size, insets and orientation; focusing a field or scrolling from code,
scroll events; `TextField` max length, formatters, validation; explicit
animations, transforms (rotate/scale/translate), Hero transitions; custom
painting; tappable text spans; full-screen modals and free overlays; a
collapsing app bar; RTL. The crate is not published: apps depend on a krabik
checkout by path. Known rough edges: [TODO.md](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/TODO.md), "Known rough edges".

## More

[Tutorial](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/tutorial/README.md) (builds a Notes app step by step) ·
[Reference](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/reference/README.md) · [Recipes](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/recipes/README.md) ·
[How it works](/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/docs/internals/README.md)
