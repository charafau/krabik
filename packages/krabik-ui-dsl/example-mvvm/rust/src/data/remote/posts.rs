//! The posts API, as the server shapes it: data transfer objects (DTOs) that
//! mirror the JSON, and a data source that fetches them.
//!
//! A data source does one thing, here talking to one API, and returns the
//! server's shapes. Turning them into the app's models is the repository's
//! job.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::core::task::Task;
use crate::data::rest_client::{HttpError, RestClient};

/// A post as the API sends it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostDto {
    pub id: u32,
    pub user_id: u32,
    pub title: String,
    pub body: String,
}

/// A comment as the API sends it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentDto {
    pub id: u32,
    pub post_id: u32,
    pub name: String,
    pub email: String,
    pub body: String,
}

/// The body of a new post.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPostDto {
    pub user_id: u32,
    pub title: String,
    pub body: String,
}

/// Where posts come from over the network. A trait, so the repository can
/// be tested with a fake.
pub trait PostsRemoteDataSource: Send + Sync {
    fn posts(&self) -> Task<Vec<PostDto>, HttpError>;
    fn post(&self, id: u32) -> Task<PostDto, HttpError>;
    fn comments(&self, post_id: u32) -> Task<Vec<CommentDto>, HttpError>;
    fn create(&self, post: NewPostDto) -> Task<PostDto, HttpError>;
}

/// The real API, through the shared [`RestClient`].
pub struct HttpPostsRemote {
    client: Arc<RestClient>,
}

impl HttpPostsRemote {
    pub fn new(client: Arc<RestClient>) -> Self {
        Self { client }
    }
}

impl PostsRemoteDataSource for HttpPostsRemote {
    fn posts(&self) -> Task<Vec<PostDto>, HttpError> {
        let client = self.client.clone();
        Box::pin(async move { client.get("/posts").await })
    }

    fn post(&self, id: u32) -> Task<PostDto, HttpError> {
        let client = self.client.clone();
        Box::pin(async move { client.get(&format!("/posts/{id}")).await })
    }

    fn comments(&self, post_id: u32) -> Task<Vec<CommentDto>, HttpError> {
        let client = self.client.clone();
        Box::pin(async move { client.get(&format!("/posts/{post_id}/comments")).await })
    }

    fn create(&self, post: NewPostDto) -> Task<PostDto, HttpError> {
        let client = self.client.clone();
        Box::pin(async move { client.post("/posts", &post).await })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn posts_are_read_from_the_api_json() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/posts/1/comments"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"[{"postId":1,"id":3,"name":"n","email":"e@x.io","body":"b"}]"#,
                "application/json",
            ))
            .mount(&server)
            .await;
        let client = Arc::new(RestClient::new(server.uri(), Duration::from_secs(2)).unwrap());
        let comments = HttpPostsRemote::new(client).comments(1).await.unwrap();
        assert_eq!(comments[0].post_id, 1);
        assert_eq!(comments[0].email, "e@x.io");
    }
}
