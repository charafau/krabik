//! The composition root: the one place that builds the real dependencies
//! and wires them together.
//!
//! Every other type receives what it needs through its constructor
//! (`PostsViewModel::new(repository, runtime)`), as a trait object, and never
//! reaches for a global. Tests build the same types with fakes instead. No
//! dependency injection crate is needed for that: it is plain constructor
//! injection, and the compiler checks the wiring.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::runtime::{Handle, Runtime};

use crate::data::local::posts::InMemoryPosts;
use crate::data::remote::posts::HttpPostsRemote;
use crate::data::repository::posts::{DefaultPostsRepository, PostsRepository};
use crate::data::rest_client::RestClient;

/// The API the app talks to.
pub const API_URL: &str = "https://jsonplaceholder.typicode.com";

/// How long a request may take before it counts as failed.
const TIMEOUT: Duration = Duration::from_secs(10);

/// What the view models may be given. Cheap to clone: every field is shared.
#[derive(Clone)]
pub struct AppDependencies {
    /// Where repository tasks run.
    pub runtime: Handle,
    pub posts: Arc<dyn PostsRepository>,
}

impl AppDependencies {
    /// The real dependencies, built once for the whole process: every app
    /// instance the framework creates (a recreated activity, a second iOS
    /// scene) shares the same runtime, client and cache.
    pub fn shared() -> Self {
        static SHARED: OnceLock<AppDependencies> = OnceLock::new();
        SHARED.get_or_init(Self::build).clone()
    }

    fn build() -> Self {
        let runtime: &'static Runtime = {
            static RUNTIME: OnceLock<Runtime> = OnceLock::new();
            RUNTIME.get_or_init(|| {
                tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .thread_name("app-io")
                    .enable_all()
                    .build()
                    .expect("cannot start the tokio runtime")
            })
        };
        // Building the client only fails when TLS cannot be set up at all;
        // the app cannot work without it, so it stops here with the reason.
        let client =
            Arc::new(RestClient::new(API_URL, TIMEOUT).expect("cannot build the HTTP client"));
        let remote = Arc::new(HttpPostsRemote::new(client));
        let local = Arc::new(InMemoryPosts::default());
        Self {
            runtime: runtime.handle().clone(),
            posts: Arc::new(DefaultPostsRepository::new(remote, local)),
        }
    }
}
