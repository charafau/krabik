# A layered app: MVVM, dependency injection, reqwest and a railway

A posts reader for [JSONPlaceholder](https://jsonplaceholder.typicode.com):
a list, a post with its comments, and a form that publishes a new post. It is
small on purpose. Its point is the structure: the layers Flutter's
[app architecture guide](https://docs.flutter.dev/app-architecture) recommends,
written for krabik, with real HTTP through `reqwest` on tokio and every
failure on a typed railway.

The guide that explains the choices is
[`docs/recipes/app-architecture.md`](../docs/recipes/app-architecture.md).

## The layers

```text
 ui/<screen>/view.rs         state -> widgets; sends messages        View
 ui/<screen>/view_model.rs   state + dependencies; update            ViewModel
 ui/<screen>/state.rs        plain data, Load<T> per request          ViewModel state
 data/repository/posts.rs    app models, cache, AppError              Repository
 data/remote/posts.rs        the API's DTOs                           Data source
 data/local/posts.rs         the cache                                Data source
 data/rest_client.rs         reqwest, JSON, HttpError                 API client
 domain/post.rs              Post, Comment, NewPost (validated)       Models
 di.rs                       builds the real objects once             Composition root
 core/                       AppError, rail.rs, task.rs (tokio bridge)
```

Each layer only calls the one below it, through a trait. Each takes its
dependencies in its constructor as `Arc<dyn Trait>`, so a test swaps any of
them for a fake.

## One request, through every layer

Tapping "Retry" on the posts screen:

1. **View.** The button carries `PostsMsg::Load`. The app wraps it in
   `Msg::Posts` and calls `PostsViewModel::update`.
2. **View model.** It sets `posts = Load::Loading` and returns
   `task::run(&runtime, repository.posts(), PostsMsg::Loaded)`. That is a
   `Command`: `update` returns at once, and the screen shows a spinner.
3. **Bridge.** `task::run` spawns the repository's future on the app's tokio
   runtime and sends its result back through a `Command::dispatcher`.
4. **Repository.** It asks the remote data source. On success it keeps a copy
   in the cache (a tee) and maps DTOs to `Post`s. On failure it converts the
   `HttpError` to an `AppError`; if that is `Offline` and the cache has posts,
   `or_else` switches back to the success track with `from_cache: true`.
5. **Data source and client.** `HttpPostsRemote` calls
   `RestClient::get("/posts")`. The client sends, checks the status, decodes
   the JSON. Each `?` is a switch onto the failure track.
6. **Back up.** The result arrives as `PostsMsg::Loaded(Result<Posts,
   AppError>)`. The view model stores it as `Load::Ready` or `Load::Failed`,
   and the view draws whichever it is: the list, a banner over cached posts,
   or the error with "Retry" when `AppError::can_retry` says it may help.

## Tests

Every layer is tested against fakes of the one below, without a device:

| Layer | How |
|---|---|
| `RestClient`, `HttpPostsRemote` | `#[tokio::test]` against a local `wiremock` server: success, POST body, 503, wrong JSON, timeout, and a refused connection |
| Repository | fake data sources: mapping, caching, offline fallback, `try_join!`, create |
| View models | a `FakeRepository`; send the message, check the state and that a command came back, then send the result message yourself |
| Views | build for each `Load` state and look for the text |
| App | navigation, and a late result for a post that is no longer open being dropped |

```sh
cargo test --manifest-path rust/Cargo.toml
```

## Platform notes

- **TLS.** `reqwest` 0.13 uses rustls. On iOS it verifies with the system's
  trust store. On Android that verifier needs JNI setup, so `RestClient::new`
  trusts the Mozilla roots from `webpki-root-certs` instead.
- **C code.** rustls's crypto (`aws-lc`) is C, compiled by the `cc` crate. The
  Android build points `CC_<target>` and `AR_<target>` at the NDK
  (`shared/android/rust.gradle.kts`), so this works without setup.
- **INTERNET permission.** In `android/app/src/main/AndroidManifest.xml`.
- **Hot reload.** Views and view models reload with `krabik watch`. The
  repository and the runtime were built by the first library and keep its
  code until the app restarts.

## Run it

```sh
krabik run                     # Android
krabik run --platform ios      # iOS simulator
```
