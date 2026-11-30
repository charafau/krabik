//! The single source of posts for the view models.
//!
//! A repository hides where data comes from. It asks the data sources,
//! turns their DTOs into the app's models, keeps the cache up to date, and
//! puts every failure on the app's track as an [`AppError`]. View models only
//! see this trait, never a data source.

use std::sync::Arc;

use crate::core::error::AppError;
use crate::core::task::Task;
use crate::data::local::posts::PostsLocalDataSource;
use crate::data::remote::posts::{CommentDto, NewPostDto, PostDto, PostsRemoteDataSource};
use crate::domain::post::{Comment, NewPost, Post, PostDetail, Posts};

/// Everything the screens can do with posts.
pub trait PostsRepository: Send + Sync {
    /// The posts, from the network, or from the cache when offline.
    fn posts(&self) -> Task<Posts, AppError>;
    /// One post with its comments.
    fn detail(&self, id: u32) -> Task<PostDetail, AppError>;
    /// Sends a new post; the answer is the post as the server stored it.
    fn create(&self, post: NewPost) -> Task<Post, AppError>;
}

/// The repository over a remote and a local data source.
pub struct DefaultPostsRepository {
    remote: Arc<dyn PostsRemoteDataSource>,
    local: Arc<dyn PostsLocalDataSource>,
}

impl DefaultPostsRepository {
    pub fn new(
        remote: Arc<dyn PostsRemoteDataSource>,
        local: Arc<dyn PostsLocalDataSource>,
    ) -> Self {
        Self { remote, local }
    }
}

/// Every post is written by the same pretend user.
const AUTHOR: u32 = 1;

impl PostsRepository for DefaultPostsRepository {
    fn posts(&self) -> Task<Posts, AppError> {
        let remote = self.remote.clone();
        let local = self.local.clone();
        Box::pin(async move {
            remote
                .posts()
                .await
                // tee: keep a copy for when the network is gone.
                .inspect(|fresh| local.save_posts(fresh.clone()))
                .map(|fresh| posts(fresh, false))
                .map_err(AppError::from)
                // A recovery switch: offline with a cache is a success after
                // all. Any other failure stays on the failure track.
                .or_else(|error| match (error, local.posts()) {
                    (AppError::Offline, Some(cached)) => Ok(posts(cached, true)),
                    (error, _) => Err(error),
                })
        })
    }

    fn detail(&self, id: u32) -> Task<PostDetail, AppError> {
        let remote = self.remote.clone();
        Box::pin(async move {
            // Two requests at once; the first failure ends both.
            let (post, comments) = tokio::try_join!(remote.post(id), remote.comments(id))?;
            Ok(PostDetail {
                post: to_post(post),
                comments: comments.into_iter().map(to_comment).collect(),
            })
        })
    }

    fn create(&self, post: NewPost) -> Task<Post, AppError> {
        let remote = self.remote.clone();
        let local = self.local.clone();
        let body = NewPostDto {
            user_id: AUTHOR,
            title: post.title.as_str().to_owned(),
            body: post.body.as_str().to_owned(),
        };
        Box::pin(async move {
            remote
                .create(body)
                .await
                .inspect(|created| local.add_post(created.clone()))
                .map(to_post)
                .map_err(AppError::from)
        })
    }
}

fn posts(dtos: Vec<PostDto>, from_cache: bool) -> Posts {
    Posts {
        items: dtos.into_iter().map(to_post).collect(),
        from_cache,
    }
}

fn to_post(dto: PostDto) -> Post {
    Post {
        id: dto.id,
        author_id: dto.user_id,
        title: dto.title,
        body: dto.body,
    }
}

fn to_comment(dto: CommentDto) -> Comment {
    Comment {
        id: dto.id,
        author: dto.name,
        email: dto.email,
        body: dto.body,
    }
}

#[cfg(test)]
pub mod fakes {
    //! Fakes of the data sources, for the repository's tests.

    use std::sync::Mutex;

    use super::*;
    use crate::core::task::ready;
    use crate::data::local::posts::InMemoryPosts;
    use crate::data::rest_client::HttpError;

    /// A remote that answers from fixed results.
    pub struct FakeRemote {
        pub posts: Result<Vec<PostDto>, HttpError>,
        pub comments: Result<Vec<CommentDto>, HttpError>,
        pub created: Mutex<Vec<NewPostDto>>,
    }

    impl FakeRemote {
        pub fn ok() -> Self {
            Self {
                posts: Ok(vec![dto(1, "First"), dto(2, "Second")]),
                comments: Ok(vec![CommentDto {
                    id: 9,
                    post_id: 1,
                    name: "Ada".into(),
                    email: "ada@example.com".into(),
                    body: "Nice".into(),
                }]),
                created: Mutex::default(),
            }
        }

        pub fn offline() -> Self {
            Self {
                posts: Err(HttpError::Connect("no network".into())),
                comments: Err(HttpError::Connect("no network".into())),
                ..Self::ok()
            }
        }
    }

    pub fn dto(id: u32, title: &str) -> PostDto {
        PostDto {
            id,
            user_id: 1,
            title: title.into(),
            body: "Body".into(),
        }
    }

    impl PostsRemoteDataSource for FakeRemote {
        fn posts(&self) -> Task<Vec<PostDto>, HttpError> {
            ready(self.posts.clone())
        }

        fn post(&self, id: u32) -> Task<PostDto, HttpError> {
            ready(self.posts.clone().and_then(|posts| {
                posts
                    .into_iter()
                    .find(|post| post.id == id)
                    .ok_or(HttpError::Status {
                        status: 404,
                        body: String::new(),
                    })
            }))
        }

        fn comments(&self, _post_id: u32) -> Task<Vec<CommentDto>, HttpError> {
            ready(self.comments.clone())
        }

        fn create(&self, post: NewPostDto) -> Task<PostDto, HttpError> {
            self.created.lock().unwrap().push(post.clone());
            ready(Ok(PostDto {
                id: 101,
                user_id: post.user_id,
                title: post.title,
                body: post.body,
            }))
        }
    }

    pub fn repository(
        remote: FakeRemote,
    ) -> (DefaultPostsRepository, Arc<FakeRemote>, Arc<InMemoryPosts>) {
        let remote = Arc::new(remote);
        let local = Arc::new(InMemoryPosts::default());
        let repository = DefaultPostsRepository::new(remote.clone(), local.clone());
        (repository, remote, local)
    }
}

#[cfg(test)]
mod tests {
    use super::fakes::*;
    use super::*;

    #[tokio::test]
    async fn fresh_posts_are_mapped_and_cached() {
        let (repository, _, local) = repository(FakeRemote::ok());
        let posts = repository.posts().await.unwrap();
        assert!(!posts.from_cache);
        assert_eq!(posts.items[0].title, "First");
        assert_eq!(local.posts().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn offline_with_a_cache_recovers_onto_the_success_track() {
        let (repository, _, local) = repository(FakeRemote::offline());
        local.save_posts(vec![dto(7, "Cached")]);
        let posts = repository.posts().await.unwrap();
        assert!(posts.from_cache);
        assert_eq!(posts.items[0].id, 7);
    }

    #[tokio::test]
    async fn offline_without_a_cache_stays_on_the_failure_track() {
        let (repository, _, _) = repository(FakeRemote::offline());
        assert_eq!(repository.posts().await, Err(AppError::Offline));
    }

    #[tokio::test]
    async fn a_detail_joins_the_post_and_its_comments() {
        let (repository, _, _) = repository(FakeRemote::ok());
        let detail = repository.detail(1).await.unwrap();
        assert_eq!(detail.post.title, "First");
        assert_eq!(detail.comments[0].author, "Ada");
        assert_eq!(repository.detail(5).await, Err(AppError::NotFound));
    }

    #[tokio::test]
    async fn a_created_post_is_sent_and_added_to_the_cache() {
        let (repository, remote, local) = repository(FakeRemote::ok());
        let post = NewPost::validate("Hello", "A body long enough.").unwrap();
        let created = repository.create(post).await.unwrap();
        assert_eq!(created.id, 101);
        assert_eq!(remote.created.lock().unwrap()[0].title, "Hello");
        assert_eq!(local.posts().unwrap()[0].id, 101);
    }
}

/// A repository that answers from fixed results, for view model tests.
#[cfg(test)]
pub struct FakeRepository {
    pub posts: Result<Posts, AppError>,
    pub detail: Result<PostDetail, AppError>,
    /// The posts `create` was asked to send.
    pub created: std::sync::Mutex<Vec<NewPost>>,
}

#[cfg(test)]
impl FakeRepository {
    pub fn with_posts(titles: &[&str]) -> Self {
        let items: Vec<Post> = titles
            .iter()
            .zip(1..)
            .map(|(title, id)| Post {
                id,
                author_id: 1,
                title: (*title).into(),
                body: "Body".into(),
            })
            .collect();
        Self {
            detail: Ok(PostDetail {
                post: items.first().cloned().unwrap_or(Post {
                    id: 1,
                    author_id: 1,
                    title: "One".into(),
                    body: "Body".into(),
                }),
                comments: Vec::new(),
            }),
            posts: Ok(Posts {
                items,
                from_cache: false,
            }),
            created: std::sync::Mutex::default(),
        }
    }
}

#[cfg(test)]
impl PostsRepository for FakeRepository {
    fn posts(&self) -> Task<Posts, AppError> {
        crate::core::task::ready(self.posts.clone())
    }

    fn detail(&self, _id: u32) -> Task<PostDetail, AppError> {
        crate::core::task::ready(self.detail.clone())
    }

    fn create(&self, post: NewPost) -> Task<Post, AppError> {
        self.created.lock().unwrap().push(post.clone());
        crate::core::task::ready(Ok(Post {
            id: 101,
            author_id: 1,
            title: post.title.as_str().to_owned(),
            body: post.body.as_str().to_owned(),
        }))
    }
}
