use crate::observability;
use crate::{ReqwestStreamOptions, StreamBodyResult};
use bytes::Bytes;
use http_streams_core::BytesStreamFormat;

/// Extension trait for [`reqwest::Response`] that provides streaming support for raw bytes.
///
/// The name `bytes_stream` belongs to [`reqwest::Response::bytes_stream`], which yields the
/// body's chunks as they arrive; the methods here yield frames split on a delimiter.
pub trait BytesStreamResponse {
    /// Streams the response as frames of raw bytes, split as `format` says.
    ///
    /// `max_obj_len` is the maximum length of a frame in bytes, not counting its delimiter. A
    /// frame that reaches it without a delimiter is yielded as it is, and the rest of the body
    /// continues in the next one; that is not an error. With no delimiter every frame is
    /// therefore exactly `max_obj_len` bytes except the last, and [`usize::MAX`] yields the
    /// whole body as one item, held in memory until the body ends.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use futures::TryStreamExt as _;
    /// use reqwest_streams::{BytesStreamFormat, BytesStreamResponse as _};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let mut frames = reqwest::get("http://localhost:8080/records")
    ///         .await?
    ///         .bytes_frames_stream(BytesStreamFormat::new().with_delimiter("\n"), MAX_OBJ_LEN);
    ///
    ///     while let Some(frame) = frames.try_next().await? {
    ///         println!("{} bytes", frame.len());
    ///     }
    ///
    ///     Ok(())
    /// }
    /// ```
    fn bytes_frames_stream(
        self,
        format: BytesStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send;

    /// Streams the response as frames of raw bytes, with [`ReqwestStreamOptions`].
    ///
    /// [`ReqwestStreamOptions::max_obj_len`] limits the frame length as in
    /// [`bytes_frames_stream`](Self::bytes_frames_stream), and the options give you the
    /// observability hooks: see [`ReqwestStreamOptions::on_error`] and
    /// [`ReqwestStreamOptions::on_progress`].
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::{BytesStreamFormat, BytesStreamResponse as _, ReqwestStreamOptions};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let _frames = reqwest::get("http://localhost:8080/records")
    ///         .await?
    ///         .bytes_frames_stream_with_options(
    ///             BytesStreamFormat::new().with_delimiter("\n"),
    ///             ReqwestStreamOptions::new()
    ///                 .max_obj_len(64 * 1024)
    ///                 .on_error(|err| eprintln!("stream error: {err}")),
    ///         );
    ///
    ///     Ok(())
    /// }
    /// ```
    fn bytes_frames_stream_with_options(
        self,
        format: BytesStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send;
}

impl BytesStreamResponse for reqwest::Response {
    fn bytes_frames_stream(
        self,
        format: BytesStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send {
        self.bytes_frames_stream_with_options(
            format,
            ReqwestStreamOptions::new().max_obj_len(max_obj_len),
        )
    }

    fn bytes_frames_stream_with_options(
        self,
        format: BytesStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send {
        observability::decode_response(self, format, "bytes", options)
    }
}
