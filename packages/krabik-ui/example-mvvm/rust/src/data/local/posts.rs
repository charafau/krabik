//! Posts kept on the device. Here an in-memory cache; a real app would put a
//! database or a file behind the same trait.

use std::sync::Mutex;

use crate::data::remote::posts::PostDto;

/// Where posts are kept between requests. Reading and writing memory cannot
/// fail and does not wait, so these methods are plain calls, not tasks.
pub trait PostsLocalDataSource: Send + Sync {
    /// The posts saved last, or `None` before the first save.
    fn posts(&self) -> Option<Vec<PostDto>>;
    fn save_posts(&self, posts: Vec<PostDto>);
    /// Adds a post at the top, as a newly created one.
    fn add_post(&self, post: PostDto);
}

/// The posts in memory, for as long as the app runs.
#[derive(Debug, Default)]
pub struct InMemoryPosts {
    posts: Mutex<Option<Vec<PostDto>>>,
}

impl PostsLocalDataSource for InMemoryPosts {
    fn posts(&self) -> Option<Vec<PostDto>> {
        self.posts.lock().ok()?.clone()
    }

    fn save_posts(&self, posts: Vec<PostDto>) {
        if let Ok(mut saved) = self.posts.lock() {
            *saved = Some(posts);
        }
    }

    fn add_post(&self, post: PostDto) {
        if let Ok(mut saved) = self.posts.lock() {
            saved.get_or_insert_with(Vec::new).insert(0, post);
        }
    }
}
