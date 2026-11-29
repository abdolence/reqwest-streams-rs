//! Streaming a raw bytes request body.

use crate::stream_body::{ReqwestStreamBody, StreamBodyRequest};
use futures::Stream;
use http_streams_core::BytesStreamFormat;

/// Extension trait for [`reqwest::RequestBuilder`] that streams a raw bytes request body.
///
/// The `try_` variant takes a fallible source stream. See [`ReqwestStreamBody`] for the HTTP
/// caveats that apply to every streamed request body.
pub trait BytesStreamRequest {
    /// Streams `stream` as raw bytes, written as `format` says, setting
    /// `Content-Type: application/octet-stream`.
    ///
    /// An item is anything that is a byte slice: `Bytes`, `Vec<u8>`, `String`.
    ///
    /// ```rust,no_run
    /// use futures::stream;
    /// use reqwest_streams::{BytesStreamFormat, BytesStreamRequest as _};
    ///
    /// # async fn run() -> Result<(), Box<dyn std::error::Error>> {
    /// let records = stream::iter(vec![vec![0u8, 1, 2], vec![3, 4]]);
    ///
    /// reqwest::Client::new()
    ///     .post("http://localhost:8080/ingest")
    ///     .bytes_stream_body(BytesStreamFormat::new().with_delimiter("\n"), records)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    fn bytes_stream_body<S, T>(
        self,
        format: BytesStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        T: AsRef<[u8]> + Send + 'static,
        S: Stream<Item = T> + Send + 'static;

    /// Streams a fallible `stream` as raw bytes.
    fn try_bytes_stream_body<S, T, E>(
        self,
        format: BytesStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        T: AsRef<[u8]> + Send + 'static,
        S: Stream<Item = Result<T, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static;
}

impl BytesStreamRequest for reqwest::RequestBuilder {
    fn bytes_stream_body<S, T>(
        self,
        format: BytesStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        T: AsRef<[u8]> + Send + 'static,
        S: Stream<Item = T> + Send + 'static,
    {
        self.stream_body(ReqwestStreamBody::new(format, stream))
    }

    fn try_bytes_stream_body<S, T, E>(
        self,
        format: BytesStreamFormat,
        stream: S,
    ) -> reqwest::RequestBuilder
    where
        T: AsRef<[u8]> + Send + 'static,
        S: Stream<Item = Result<T, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static,
    {
        self.stream_body(ReqwestStreamBody::try_new(format, stream))
    }
}
