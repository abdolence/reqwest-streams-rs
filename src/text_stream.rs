use crate::observability;
use crate::{ReqwestStreamOptions, StreamBodyResult};
use http_streams_core::TextStreamFormat;

/// Extension trait for [`reqwest::Response`] that provides streaming support for UTF-8 text.
pub trait TextStreamResponse {
    /// Streams the response as text, split as `format` says.
    ///
    /// `max_obj_len` is the maximum length of an item in bytes, not counting its delimiter. An
    /// item that reaches it without a delimiter is yielded as it is, and the rest of the body
    /// continues in the next one; that is not an error. The cut falls after the last whole
    /// character, so an item can be up to three bytes shorter than the limit, and a limit under
    /// four bytes is treated as four. With no delimiter the body is cut into items of
    /// `max_obj_len` bytes, and [`usize::MAX`] yields the whole body as one item, held in memory
    /// until the body ends.
    ///
    /// An item that is not valid UTF-8 is yielded as an error and the stream carries on with the
    /// next one.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use futures::TryStreamExt as _;
    /// use reqwest_streams::{TextStreamFormat, TextStreamResponse as _};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let mut lines = reqwest::get("http://localhost:8080/lines")
    ///         .await?
    ///         .text_stream(TextStreamFormat::new().with_delimiter("\n"), MAX_OBJ_LEN);
    ///
    ///     while let Some(line) = lines.try_next().await? {
    ///         println!("{line}");
    ///     }
    ///
    ///     Ok(())
    /// }
    /// ```
    fn text_stream(
        self,
        format: TextStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send;

    /// Streams the response as text, with [`ReqwestStreamOptions`].
    ///
    /// [`ReqwestStreamOptions::max_obj_len`] limits the item length as in
    /// [`text_stream`](Self::text_stream), and the options give you the observability hooks: see
    /// [`ReqwestStreamOptions::on_error`] and [`ReqwestStreamOptions::on_progress`].
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::{ReqwestStreamOptions, TextStreamFormat, TextStreamResponse as _};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let _lines = reqwest::get("http://localhost:8080/lines")
    ///         .await?
    ///         .text_stream_with_options(
    ///             TextStreamFormat::new().with_delimiter("\n"),
    ///             ReqwestStreamOptions::new()
    ///                 .max_obj_len(64 * 1024)
    ///                 .on_error(|err| eprintln!("stream error: {err}")),
    ///         );
    ///
    ///     Ok(())
    /// }
    /// ```
    fn text_stream_with_options(
        self,
        format: TextStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send;
}

impl TextStreamResponse for reqwest::Response {
    fn text_stream(
        self,
        format: TextStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send {
        self.text_stream_with_options(format, ReqwestStreamOptions::new().max_obj_len(max_obj_len))
    }

    fn text_stream_with_options(
        self,
        format: TextStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send {
        observability::decode_response(self, format, "text", options)
    }
}
