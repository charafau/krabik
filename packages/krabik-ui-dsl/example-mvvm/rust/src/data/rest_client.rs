//! A thin layer over `reqwest`: one base URL, timeouts, JSON in and out, and
//! a typed error for every way a request can fail.
//!
//! The client knows HTTP and nothing about posts. Data sources call it with
//! a path and a type to decode into.

use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

/// Every way a request can fail, kept as data the next layer can match on.
///
/// `reqwest::Error` is neither `Clone` nor `PartialEq`, and messages that
/// carry an error must be both, so the client classifies it here and keeps
/// only the description.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum HttpError {
    /// No connection: no network, DNS failure, refused, TLS failure.
    #[error("cannot reach the server: {0}")]
    Connect(String),
    #[error("the server did not answer in time")]
    Timeout,
    /// The server answered, with a status that is not a success.
    #[error("HTTP {status}")]
    Status { status: u16, body: String },
    /// The answer was not the JSON the caller expected.
    #[error("unexpected response: {0}")]
    Decode(String),
    /// Anything else: a bad URL, a body that would not encode.
    #[error("request failed: {0}")]
    Request(String),
}

impl From<reqwest::Error> for HttpError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else if error.is_connect() {
            Self::Connect(error.to_string())
        } else if error.is_decode() {
            Self::Decode(error.to_string())
        } else {
            Self::Request(error.to_string())
        }
    }
}

/// The app's HTTP client, shared by every data source.
#[derive(Clone, Debug)]
pub struct RestClient {
    http: reqwest::Client,
    base_url: String,
}

impl RestClient {
    /// A client for `base_url` (no trailing slash) that gives up after
    /// `timeout`.
    pub fn new(base_url: impl Into<String>, timeout: Duration) -> Result<Self, HttpError> {
        let builder = reqwest::Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout);
        // On Android reqwest's platform verifier needs JNI setup this app
        // does not do, so trust the Mozilla root certificates instead. iOS
        // and desktops use the system's trust store.
        #[cfg(target_os = "android")]
        let builder = builder.tls_certs_only(
            webpki_root_certs::TLS_SERVER_ROOT_CERTS
                .iter()
                .filter_map(|der| reqwest::Certificate::from_der(der).ok()),
        );
        Ok(Self {
            http: builder.build()?,
            base_url: base_url.into(),
        })
    }

    /// `GET {base}{path}`, decoded from JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, HttpError> {
        self.send(self.http.get(self.url(path))).await
    }

    /// `POST {base}{path}` with `body` as JSON, the answer decoded from JSON.
    pub async fn post<B, T>(&self, path: &str, body: &B) -> Result<T, HttpError>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.send(self.http.post(self.url(path)).json(body)).await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    /// The railway of one request: send, check the status, decode. Each `?`
    /// is a switch onto the failure track.
    async fn send<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, HttpError> {
        let response = request.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(HttpError::Status {
                status: status.as_u16(),
                body,
            });
        }
        Ok(response.json::<T>().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct Greeting {
        text: String,
    }

    fn client(server: &MockServer) -> RestClient {
        RestClient::new(server.uri(), Duration::from_secs(2)).unwrap()
    }

    #[tokio::test]
    async fn a_success_is_decoded() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/hello"))
            .respond_with(ResponseTemplate::new(200).set_body_json(Greeting { text: "hi".into() }))
            .mount(&server)
            .await;
        let greeting: Greeting = client(&server).get("/hello").await.unwrap();
        assert_eq!(greeting.text, "hi");
    }

    #[tokio::test]
    async fn a_post_sends_its_body_as_json() {
        let server = MockServer::start().await;
        let sent = Greeting { text: "new".into() };
        Mock::given(method("POST"))
            .and(path("/hello"))
            .and(body_json(&sent))
            .respond_with(ResponseTemplate::new(201).set_body_json(&sent))
            .mount(&server)
            .await;
        let answer: Greeting = client(&server).post("/hello", &sent).await.unwrap();
        assert_eq!(answer, sent);
    }

    #[tokio::test]
    async fn a_failing_status_keeps_its_code_and_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503).set_body_string("down"))
            .mount(&server)
            .await;
        let error = client(&server).get::<Greeting>("/hello").await.unwrap_err();
        assert_eq!(
            error,
            HttpError::Status {
                status: 503,
                body: "down".into()
            }
        );
    }

    #[tokio::test]
    async fn json_of_the_wrong_shape_is_a_decode_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("[1, 2]"))
            .mount(&server)
            .await;
        let error = client(&server).get::<Greeting>("/hello").await.unwrap_err();
        assert!(matches!(error, HttpError::Decode(_)), "{error:?}");
    }

    #[tokio::test]
    async fn no_server_is_a_connection_error() {
        // Nothing listens on port 9 of this machine.
        let client = RestClient::new("http://127.0.0.1:9", Duration::from_secs(2)).unwrap();
        let error = client.get::<Greeting>("/hello").await.unwrap_err();
        assert!(matches!(error, HttpError::Connect(_)), "{error:?}");
    }

    #[tokio::test]
    async fn a_slow_server_is_a_timeout() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(Greeting {
                        text: "late".into(),
                    })
                    .set_delay(Duration::from_millis(500)),
            )
            .mount(&server)
            .await;
        let client = RestClient::new(server.uri(), Duration::from_millis(100)).unwrap();
        let error = client.get::<Greeting>("/hello").await.unwrap_err();
        assert_eq!(error, HttpError::Timeout);
    }
}
