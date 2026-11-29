//! Streaming a UTF-8 text request body.

use crate::stream_body::{ReqwestStreamBody, StreamBodyRequest};
use futures::Stream;
use http_streams_core::TextStreamFormat;

/// Extension trait for [`reqwest::RequestBuilder`] that streams a UTF-8 text request body.
///
/// The `try_` variant takes a fallible source stream. See [`ReqwestStreamBody`] for the HTTP
/// caveats that apply to every streamed request body.
pub trait TextStreamRequest {
    /// Streams `stream` as text, written as `format` says, setting
    /// `Content-Type: text/plain; charset=utf-8`.
    ///
    /// ```rust,no_run
    /// use futures::stream;
    /// use reqwest_streams::{TextStreamFormat, TextStreamRequest as _};
    ///
    /// # async fn run() -> Result<(), Box<dyn std::error::Error>> {
    /// let lines = stream::iter(vec!["first".to_string(), "second".to_string()]);
    ///
    /// reqwest::Client::new()
    ///     .post("http://localhost:8080/ingest")
    ///     .text_stream_body(TextStreamFormat::new().with_delimiter("\n"), lines)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    fn text_stream_body<S>(self, format: TextStreamFormat, stream: S) -> reqwest::RequestBuilder
    where
        S: Stream<Item = String> + Send + 'static;

    /// Streams a fallible `stream` as text.
    fn try_text_stream_body<S, E>(
        self,
        format: TextStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        S: Stream<Item = Result<String, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static;
}

impl TextStreamRequest for reqwest::RequestBuilder {
    fn text_stream_body<S>(self, format: TextStreamFormat, stream: S) -> reqwest::RequestBuilder
    where
        S: Stream<Item = String> + Send + 'static,
    {
        self.stream_body(ReqwestStreamBody::new(format, stream))
    }

    fn try_text_stream_body<S, E>(
        self,
        format: TextStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        S: Stream<Item = Result<String, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static,
    {
        self.stream_body(ReqwestStreamBody::try_new(format, stream))
    }
}
