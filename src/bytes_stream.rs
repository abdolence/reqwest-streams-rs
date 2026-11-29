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
    /// `max_obj_len` limits the length of a frame as described on [`BytesStreamFormat`].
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
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send + 'static;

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
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send + 'static;
}

impl BytesStreamResponse for reqwest::Response {
    fn bytes_frames_stream(
        self,
        format: BytesStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send + 'static {
        self.bytes_frames_stream_with_options(
            format,
            ReqwestStreamOptions::new().max_obj_len(max_obj_len),
        )
    }

    fn bytes_frames_stream_with_options(
        self,
        format: BytesStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<Bytes>> + Send + 'static {
        observability::decode_response(self, format, options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_client::TestClient;
    use axum::{routing::get, Router};
    use axum_streams::StreamBodyAs;
    use futures::{stream, TryStreamExt};

    const RECORDS: [&[u8]; 3] = [b"one", &[0x00, 0xff, 0xfe], b"three"];

    fn newline_format() -> BytesStreamFormat {
        BytesStreamFormat::new().with_delimiter("\n")
    }

    async fn serve_records() -> TestClient {
        let app = Router::new().route(
            "/",
            get(|| async { StreamBodyAs::bytes(newline_format(), stream::iter(RECORDS)) }),
        );
        TestClient::new(app).await
    }

    #[tokio::test]
    async fn delimited_bytes_are_decoded_into_frames() {
        let client = serve_records().await;

        let frames: Vec<Bytes> = client
            .get("/")
            .send()
            .await
            .unwrap()
            .bytes_frames_stream(newline_format(), 1024)
            .try_collect()
            .await
            .unwrap();

        assert_eq!(frames, RECORDS.map(Bytes::from_static));
    }

    /// A generic caller knows nothing about `R` beyond the trait, so the stream's lifetime can
    /// only come from the trait's signature.
    async fn collect_spawned<R: BytesStreamResponse>(
        response: R,
        response_with_options: R,
    ) -> (Vec<Bytes>, Vec<Bytes>) {
        let frames = tokio::spawn(
            response
                .bytes_frames_stream(newline_format(), 1024)
                .try_collect::<Vec<_>>(),
        );
        let frames_with_options = tokio::spawn(
            response_with_options
                .bytes_frames_stream_with_options(
                    newline_format(),
                    ReqwestStreamOptions::new().max_obj_len(1024),
                )
                .try_collect::<Vec<_>>(),
        );
        (
            frames.await.unwrap().unwrap(),
            frames_with_options.await.unwrap().unwrap(),
        )
    }

    #[tokio::test]
    async fn frame_streams_can_be_spawned_from_generic_code() {
        let client = serve_records().await;
        let response = client.get("/").send().await.unwrap();
        let response_with_options = client.get("/").send().await.unwrap();

        let (frames, frames_with_options) = collect_spawned(response, response_with_options).await;

        assert_eq!(frames, RECORDS.map(Bytes::from_static));
        assert_eq!(frames_with_options, frames);
    }
}
