//! The bridge between tokio and the framework.
//!
//! The framework runs `update` on the UI thread and knows nothing about
//! tokio. The app owns one tokio runtime (see `di.rs`). A repository call is
//! a [`Task`]: a boxed future that ends on one of the two tracks. [`run`]
//! spawns it on the runtime and turns its `Result` into one message, through
//! a [`Command::dispatcher`], so the result arrives in `update` like any
//! other event.

use std::future::Future;
use std::pin::Pin;

use krabik_ui_dsl::command::Command;
use tokio::runtime::Handle;

/// Work that ends with a value or an error, and can be sent to another
/// thread.
///
/// Traits of the data layer return this instead of using `async fn`: an
/// `async fn` in a trait cannot be called through `Arc<dyn Trait>`, and the
/// dependencies are injected as trait objects so tests can swap them.
pub type Task<T, E> = Pin<Box<dyn Future<Output = Result<T, E>> + Send + 'static>>;

/// Starts `task` on the runtime; its result comes back as `to_message(result)`.
pub fn run<T, E, M>(
    runtime: &Handle,
    task: Task<T, E>,
    to_message: impl FnOnce(Result<T, E>) -> M + Send + 'static,
) -> Command<M>
where
    T: Send + 'static,
    E: Send + 'static,
    M: Send + 'static,
{
    let runtime = runtime.clone();
    Command::dispatcher(move |dispatcher| {
        runtime.spawn(async move {
            dispatcher.send(to_message(task.await));
        });
    })
}

/// A task that is already finished, for fakes in tests and for steps that
/// need no I/O.
pub fn ready<T, E>(result: Result<T, E>) -> Task<T, E>
where
    T: Send + 'static,
    E: Send + 'static,
{
    Box::pin(async move { result })
}

/// A runtime for tests that build view models. The tests send the result
/// messages themselves, so the tasks spawned on it never matter.
#[cfg(test)]
pub fn test_runtime() -> Handle {
    use std::sync::OnceLock;
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME
        .get_or_init(|| tokio::runtime::Runtime::new().expect("a tokio runtime"))
        .handle()
        .clone()
}
