use crate::observability;
use crate::{ReqwestStreamOptions, StreamBodyResult};
use http_streams_core::TextStreamFormat;

/// Extension trait for [`reqwest::Response`] that provides streaming support for UTF-8 text.
pub trait TextStreamResponse {
    /// Streams the response as text, split as `format` says.
    ///
    /// `max_obj_len` limits the length of an item as described on [`TextStreamFormat`].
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
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send + 'static;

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
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send + 'static;
}

impl TextStreamResponse for reqwest::Response {
    fn text_stream(
        self,
        format: TextStreamFormat,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send + 'static {
        self.text_stream_with_options(format, ReqwestStreamOptions::new().max_obj_len(max_obj_len))
    }

    fn text_stream_with_options(
        self,
        format: TextStreamFormat,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<String>> + Send + 'static {
        observability::decode_response(self, format, options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_client::TestClient;
    use axum::{routing::get, Router};
    use axum_streams::StreamBodyAs;
    use futures::{stream, StreamExt, TryStreamExt};

    const LINES: [&str; 3] = ["alpha", "bêta ✓", "gamma"];

    fn newline_format() -> TextStreamFormat {
        TextStreamFormat::new().with_delimiter("\n")
    }

    async fn serve_lines() -> TestClient {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    newline_format(),
                    stream::iter(LINES.map(String::from)).map(Ok::<_, axum::Error>),
                )
            }),
        );
        TestClient::new(app).await
    }

    #[tokio::test]
    async fn delimited_text_is_decoded_into_items() {
        let client = serve_lines().await;

        let lines: Vec<String> = client
            .get("/")
            .send()
            .await
            .unwrap()
            .text_stream(newline_format(), 1024)
            .try_collect()
            .await
            .unwrap();

        assert_eq!(lines, LINES);
    }

    /// A generic caller knows nothing about `R` beyond the trait, so the stream's lifetime can
    /// only come from the trait's signature.
    async fn collect_spawned<R: TextStreamResponse>(
        response: R,
        response_with_options: R,
    ) -> (Vec<String>, Vec<String>) {
        let lines = tokio::spawn(
            response
                .text_stream(newline_format(), 1024)
                .try_collect::<Vec<_>>(),
        );
        let lines_with_options = tokio::spawn(
            response_with_options
                .text_stream_with_options(
                    newline_format(),
                    ReqwestStreamOptions::new().max_obj_len(1024),
                )
                .try_collect::<Vec<_>>(),
        );
        (
            lines.await.unwrap().unwrap(),
            lines_with_options.await.unwrap().unwrap(),
        )
    }

    #[tokio::test]
    async fn text_streams_can_be_spawned_from_generic_code() {
        let client = serve_lines().await;
        let response = client.get("/").send().await.unwrap();
        let response_with_options = client.get("/").send().await.unwrap();

        let (lines, lines_with_options) = collect_spawned(response, response_with_options).await;

        assert_eq!(lines, LINES);
        assert_eq!(lines_with_options, lines);
    }
}
