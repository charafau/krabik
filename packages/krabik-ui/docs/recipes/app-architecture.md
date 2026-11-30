# App architecture: MVVM, dependency injection and HTTP

For applications, not for changing the framework. This recipe shows how to
structure an app that talks to a server: views, view models, repositories,
data sources and a REST client, wired by dependency injection, with failures
on a typed railway. It follows Flutter's
[app architecture guide](https://docs.flutter.dev/app-architecture) (MVVM)
where krabik allows it, and says where it differs.

The app is [`example-mvvm`](../../example-mvvm/README.md): a posts reader
for JSONPlaceholder, with a list, a detail screen and a form. Every listing
below is from it.

## The mapping

krabik is Elm-style: state, messages, `update`, `view`. MVVM fits on top of
that without fighting it.

| Flutter | krabik | In `example-mvvm` |
|---|---|---|
| View (a widget) | a function from state to `Widget<Msg>` | `ui/posts/view.rs` |
| ViewModel (`ChangeNotifier`) | a struct with the state and its dependencies, and `update` | `ui/posts/view_model.rs` |
| A view model's commands | the variants of its message enum | `PostsMsg::Load`, `PostsMsg::Refresh` |
| `notifyListeners()` | nothing: the framework renders after every message | |
| UI state | a plain struct; each request a `Load<T>` | `ui/posts/state.rs`, `ui/load.rs` |
| Repository | a trait returning app models and `AppError` | `data/repository/posts.rs` |
| Service | a data source trait per source | `data/remote/posts.rs`, `data/local/posts.rs` |
| API client | a thin wrapper over `reqwest` | `data/rest_client.rs` |
| `provider` | constructor injection from one composition root | `di.rs` |
| `Result` (the guide's own) | `Result<T, AppError>` | everywhere |

The rule from Flutter holds: each layer only calls the one below it.

## The view: a function of the state

```rust,ignore
pub fn view(state: &PostsState) -> Widget<PostsMsg> {
    match &state.posts {
        Load::Idle | Load::Loading => loading(),
        Load::Failed(error) => failure(error, PostsMsg::Load),
        Load::Ready(posts) => list(state, posts),
    }
}
```

No logic and no dependencies: it reads the state and attaches messages. It is
tested by building it for each state.

## The view model: state plus dependencies

```rust,ignore
pub struct PostsViewModel {
    state: PostsState,
    repository: Arc<dyn PostsRepository>,
    runtime: Handle,
}

pub fn update(&mut self, msg: PostsMsg) -> Command<PostsMsg> {
    match msg {
        PostsMsg::Load => {
            self.state.posts = Load::Loading;
            return task::run(&self.runtime, self.repository.posts(), PostsMsg::Loaded);
        }
        PostsMsg::Loaded(result) => self.state.posts = result.into(),
        // ...
    }
    Command::none()
}
```

`update` never waits. Work that does I/O becomes a `Command`, and its result
comes back as a message (`Loaded`) that `update` stores.

**Navigation is the app's, not the view model's.** `PostsMsg::Open(id)` is a
message the view model ignores; the app's `update` matches it first and pushes
the screen. A view model therefore never knows the other screens.

**One view model per open screen.** The app keeps
`detail: Option<PostDetailViewModel>`, creates it when the screen is pushed
and drops it when the screen is popped. A result can arrive after the user
left. Messages for the detail screen carry the post id
(`Msg::Detail(id, msg)`), and the app drops one whose id is not the open
post's.

## The data layer

**Repository**: the only thing view models see. It returns app models, never
DTOs, and `AppError`, never `HttpError`. It decides where data comes from:

```rust,ignore
remote
    .posts()
    .await
    .inspect(|fresh| local.save_posts(fresh.clone()))   // tee: cache a copy
    .map(|fresh| posts(fresh, false))                    // DTOs -> models
    .map_err(AppError::from)                             // HttpError -> AppError
    .or_else(|error| match (error, local.posts()) {      // recovery switch
        (AppError::Offline, Some(cached)) => Ok(posts(cached, true)),
        (error, _) => Err(error),
    })
```

**Data sources**: one per source, each returning that source's own shapes.
The remote one returns DTOs with `serde` derives; the local one is a cache
behind a trait, so a database could replace it.

**REST client**: base URL, timeouts, JSON. It classifies `reqwest::Error`
into `HttpError` (`Connect`, `Timeout`, `Status`, `Decode`, `Request`). That
also makes it `Clone + PartialEq`, which a message needs.

## Async: tokio next to the framework

The framework runs `update` on the UI thread and has no async runtime. The
app creates one tokio runtime and gives its `Handle` to the view models.
`task::run` is the bridge, about ten lines:

```rust,ignore
pub fn run<T, E, M>(
    runtime: &Handle,
    task: Task<T, E>,
    to_message: impl FnOnce(Result<T, E>) -> M + Send + 'static,
) -> Command<M> {
    let runtime = runtime.clone();
    Command::dispatcher(move |dispatcher| {
        runtime.spawn(async move { dispatcher.send(to_message(task.await)) });
    })
}
```

Data layer traits return `Task<T, E>`, a `Pin<Box<dyn Future<Output =
Result<T, E>> + Send>>`, not `async fn`. An `async fn` in a trait cannot be
called through `Arc<dyn Trait>`, and trait objects are what make injection
and fakes simple. Each implementation clones its `Arc`s into an
`async move` block.

Why not `reqwest::blocking` in `Command::perform`? It works and is simpler.
tokio is worth it when requests run together (`tokio::try_join!` in the
repository's `detail`), when one client should share its connection pool, or
when you want timeouts and cancellation from tokio.

## Dependency injection

No container and no crate. `di.rs` builds the real objects once and hands out
clones:

```rust,ignore
#[derive(Clone)]
pub struct AppDependencies {
    pub runtime: Handle,
    pub posts: Arc<dyn PostsRepository>,
}

pub fn install() {
    set_app_factory(|| MvvmApp::new(AppDependencies::shared()));
}
```

Everything below receives its dependencies in `new`. A test builds
`AppDependencies` with a `FakeRepository`, a repository with fake data
sources, a data source with a `RestClient` pointed at a local mock server.
The compiler checks the wiring: a missing dependency is a missing argument.

`shared()` builds once per process because the factory may run more than
once (a second iOS scene). The runtime, the HTTP client and the cache are
then shared, as they should be.

## Errors: a typed railway, not `anyhow`

Each layer has its own error type and a `From` into the next:

```text
reqwest::Error -> HttpError -> AppError -> what the view shows
```

so `?`, `map_err(AppError::from)` and `try_join!` move a failure from one
layer's track to the next. `AppError` says what the user can act on
(`Offline`, `Timeout`, `NotFound`, `Server(code)`, `Invalid(fields)`, ...),
and `can_retry()` decides whether the view offers "Retry".

Do not use `anyhow` here. It erases the type: a view model could no longer
match on `Offline`, and tests could only compare strings. `thiserror` derives
`Display`, `Error` and `From`, and keeps every error a plain enum.

Validation is the railway's parallel form, from
[Railway-oriented programming](railway-oriented-programming.md): every field
is checked, every failure reported, and only a valid `NewPost` reaches the
repository.

```rust,ignore
validate2(check(Title::parse(title)), check(Body::parse(body)))
    .map(|(title, body)| NewPost { title, body })
    .map_err(AppError::Invalid)
```

## Testing each layer

| Layer | Fake below it | Example |
|---|---|---|
| REST client, remote source | a `wiremock` server | `a_failing_status_keeps_its_code_and_body` |
| Repository | `FakeRemote`, `InMemoryPosts` | `offline_with_a_cache_recovers_onto_the_success_track` |
| View model | `FakeRepository` | `a_failed_refresh_keeps_the_posts_on_screen` |
| View | a state value | `every_state_has_a_view` |
| App | `AppDependencies` with fakes | `a_late_result_for_another_post_is_dropped` |

View model tests follow [chapter 11](../tutorial/11-background-work-and-timers.md):
send the message that starts the work and check that a command came back;
then send the result message yourself and check the state. Nothing waits for
the network.

## What to watch for

- **HTTPS on Android.** reqwest 0.13's platform verifier needs JNI setup on
  Android. `example-mvvm` gives the client the Mozilla roots there instead
  (`webpki-root-certs` and `tls_certs_only`).
- **C dependencies.** rustls's crypto is C; the Android build sets
  `CC_<target>` and `AR_<target>` to the NDK's tools for it.
- **INTERNET permission** in the Android manifest.
- **Hot reload** reloads views and view models. Repositories are trait
  objects built by the first library and keep their code until a restart.
- **Messages must be `Clone + PartialEq`**, so errors in them must be too:
  convert library errors at the client, keep their description as a string.

## Where this lives

- `example-mvvm/rust/src/`: the whole app; `README.md` traces one request
  through every layer.
- `example-rop/`: the railway in depth, on a sign-up form.
- `rust/src/command.rs`: `Command::dispatcher`, `Dispatcher`.
