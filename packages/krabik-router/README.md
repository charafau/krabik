# krabik-router

Typed routes for [krabik-ui-dsl](../krabik-ui-dsl) apps, in the spirit of
Flutter's go_router: the app's pages are an enum with a path each, and a
`Router` in the app's state turns the pages the user opened into the native
screen stack. It adds:

- **Typed pages.** `#[route("/notes/:id")] Note { id: u32 }`: the compiler
  checks every page and its parameters, and the same paths serve deep links.
- **`push`, `pop`, `go`.** `go(page)` shows a page with the pages above it
  behind it, so back leads somewhere sensible after a deep link.
- **Guards.** One function of the app's state decides what is shown: a
  splash while the session loads, the login page instead of a page that
  needs a user, and the page itself again once the user signed in.
- **Tabs with their own stacks**, like go_router's `StatefulShellRoute`.
- **Deep links**: `myapp://notes/2` and `https://example.com/notes/2`.

It is plain Rust on top of the framework's navigation (`App::navigation`,
`App::screen`, `App::open_url`). Nothing native is added.

The [example](example) app uses all of it.

## Add it

```toml
# rust/Cargo.toml of the app
[dependencies]
krabik-router = { path = "<krabik checkout>/packages/krabik-router" }
```

## Pages

```rust
use krabik_router::Routes;

#[derive(Clone, Debug, PartialEq, Routes)]
pub enum Page {
    #[route("/notes")]
    Notes,
    #[route("/notes/:id")]
    Note { id: u32 },
    #[route("/notes/:id/edit")]
    Edit { id: u32 },
    #[route("/settings", transition = Fade)]
    Settings,
    #[route("/login")]
    Login,
}
```

- A segment `:name` is a parameter, read into the variant's field `name`
  with `FromStr` and written back with `Display`. Its value is
  percent-encoded, so a `String` parameter may hold `/` or spaces.
- `transition = Slide | Fade | None` chooses how the screen arrives;
  `Slide` is the default.
- A fixed segment wins over a parameter: `/notes/new` matches `NewNote`
  before `/notes/:id` tries to read `new` as an id.
- A query string, a fragment and a trailing `/` are ignored.
- The derive refuses, with a message that says why: a parameter without a
  field, a field without a parameter, two variants with the same pattern,
  and a pattern without a leading `/`.

What a page knows (`Routes`):

| | |
|---|---|
| `Page::parse("/notes/2")` | `Some(Page::Note { id: 2 })` |
| `page.path()` | `"/notes/2"`; also the screen's key |
| `page.parent()` | the page at the longest part of the path that is a route: `/notes/2/edit` → `/notes/2` → `/notes` |
| `page.chain()` | the page with every page above it, the top one first |
| `page.is_under(&ancestor)` | whether the path starts with the ancestor's path |
| `Page::from_url(url)` | the page a deep link opens |

## The router

The router is a value in the app's state. `update` changes it, and the app
hands it to the framework:

```rust
use krabik_router::{Router, Routes};
use krabik_ui_dsl::navigation::Navigation;

pub struct Notes {
    router: Router<Page>,
    // ...
}

// in update:
Msg::Open(page) => self.router.push(page),
Msg::Back => {
    self.router.pop();
}

impl App for Notes {
    fn navigation(&self) -> Option<Navigation<Msg>> {
        Some(self.router.navigation(|page| self.guard(page)).on_back(Msg::Back))
    }

    fn screen(&self, key: &str) -> Option<Widget<Msg>> {
        Some(match self.router.page(key)? {
            Page::Notes => notes(self),
            Page::Note { id } => note(self, id),
            // ...
        })
    }
}
```

| | |
|---|---|
| `Router::new(page)` | one stack, starting at `page` with the pages above it |
| `push(page)` | opens `page` on top; the page already on top is not opened twice |
| `pop()` | leaves the top page; `false` on the first one |
| `replace(page)` | shows `page` in place of the top one |
| `go(page)`, `go_path("/notes/2")` | shows `page` with `page.chain()` behind it |
| `reset(page)` | forgets every opened page in every tab, then `go(page)` |
| `current()`, `stack()` | what the user asked for, before guards |
| `page(key)` | the page of a screen key in `App::screen` |
| `navigation(guard)` | the native stack for `App::navigation` |

Back works with no extra code: `on_back(Msg::Back)` sends `Back` for the
system back button, the back arrow and the iOS swipe, and `pop` answers it.

## Guards and authentication

`navigation` takes a guard: a function that returns the page to show
instead of a page, or `None` to show it. It reads the app's own state, so the
router has no idea of users and works with any sign-in:

```rust
pub enum Auth {
    Checking,
    SignedOut,
    SignedIn(String),
}

fn guard(&self, page: &Page) -> Option<Page> {
    let needs_user = page.is_under(&Page::Account) || matches!(page, Page::Edit { .. });
    match (&self.auth, page) {
        // Still reading the saved session (started in `App::init`).
        (Auth::Checking, _) => Some(Page::Splash),
        (Auth::SignedOut, _) if needs_user => Some(Page::Login),
        // A signed-in user never sees the login page.
        (Auth::SignedIn(_), Page::Login | Page::Splash) => Some(Page::Notes),
        _ => None,
    }
}
```

What follows from it:

- **The page that was asked for comes back.** The router keeps the guarded
  page; the screen shows the login page in its place and hides the pages
  above it. When `update` sets `self.auth` to `SignedIn`, the next render
  shows the guarded page. There is nothing to remember, no `?from=`.
- **A deep link to a protected page** works the same way: the link is
  kept, the login page shows, and the linked page follows the sign-in.
- **Loading the session.** `App::init` starts a `Command` that reads the saved
  token; the guard shows a splash until its answer arrives.
- **Signing out.** The guard hides the private pages at once. Call
  `router.reset(Page::Settings)` as well, so back and a later sign-in do not
  bring the last user's pages back.
- **A whole section**: `page.is_under(&Page::Account)` covers
  `/settings/account` and everything below it.
- **Loops.** A replacement is guarded too, up to `MAX_REDIRECTS` (8) times.
  A longer chain is a loop: it is reported with `krabik_ui_dsl::log::error`
  (`adb logcat -s krabik` on Android) and the last page shows.
- **Back from the login page** leaves the guarded page, like back from the
  page itself would.

Signing in, keeping the token and refreshing it are the app's business, with
a `Command` and a storage plugin; the guard only decides what is shown.

## Tabs

```rust
let router = Router::tabs([Page::Notes, Page::Settings]);
```

Each tab has its own stack. `select_tab(i)` shows tab `i` with the pages
opened in it, and selecting the tab on screen goes back to its root, as
native tab bars do. `go(page)` opens the tab whose root is above the page, so
a deep link to `/settings/account` lands in the Settings tab.

The bar is the framework's bottom navigation, with the tab on screen
selected:

```rust
Scaffold::new()
    .app_bar(AppBar::new("Notes"))
    .body(body)
    .bottom_navigation(
        self.router
            .bottom_navigation([
                BottomNavItem::new("Notes", Icon::new().drawable("ic_home").sf("note.text")),
                BottomNavItem::new("Settings", Icon::new().drawable("ic_settings").sf("gearshape.fill")),
            ])
            .on_select(Msg::Tab),
    )
```

Put it on every screen that should show the tabs. A tab switch shows the
other stack at once, without a transition. The native screens of the tab
that is left are rebuilt when it is shown again: the app's state survives,
native scroll positions do not.

## Deep links

`krabik create` registers the scheme `<app name>://` with both platforms: an
intent filter in the Android manifest (with `launchMode="singleTask"`, so a
link reaches the running app) and `CFBundleURLTypes` in `ios/project.yml`.
The framework hands every URL the app is opened with to `App::open_url`:

```rust
fn open_url(&self, url: &str) -> Option<Msg> {
    Page::from_url(url).map(Msg::Link)
}

// in update:
Msg::Link(page) => self.router.go(page),
```

`from_url` reads `myapp://notes/2`, `myapp:///notes/2` and
`https://example.com/notes/2` as `/notes/2`. https links (Android App Links,
iOS universal links) also need the domain to vouch for the app; see the
platforms' documentation.

Try it:

```sh
adb shell am start -a android.intent.action.VIEW -d "myapp://notes/2"
xcrun simctl openurl booted "myapp://notes/2"
```

## The example

[`example`](example) is a notes app with two tabs, an editor and account
pages behind a pretend sign-in, and the scheme `router-example://`.

```sh
cd example
krabik run                     # Android
krabik run --platform ios      # iOS simulator
cargo test --manifest-path rust/Cargo.toml
```

Then `router-example://notes/2/edit` opens the editor behind the login page.
Its UI tests: `android/app/src/androidTest/.../RouterTest.kt` (run with
`./gradlew :app:connectedDebugAndroidTest -PkrabikAbis=arm64-v8a`) and
`ios/UITests/RouterUITests.swift`.

## Checks

```sh
cargo fmt --manifest-path packages/krabik-router/Cargo.toml --all --check
cargo clippy --manifest-path packages/krabik-router/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path packages/krabik-router/Cargo.toml --workspace
cargo test --manifest-path packages/krabik-router/example/rust/Cargo.toml
```
