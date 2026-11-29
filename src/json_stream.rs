use crate::observability::{self, INITIAL_CAPACITY};
use crate::{ReqwestStreamOptions, StreamBodyResult};
use http_streams_core::{JsonArrayStreamFormat, JsonNewLineStreamFormat, JsonPath};
use serde::Deserialize;
use std::future::Future;

/// Extension trait for [`reqwest::Response`] that provides streaming support for the JSON array
/// and JSON Lines (NL/NewLines) formats.
pub trait JsonStreamResponse {
    /// Streams the response as a JSON array.
    ///
    /// The stream will [`Deserialize`] entries as type `T` with a maximum size of `max_obj_len`
    /// bytes. If `max_obj_len` is [`usize::MAX`], lines will be read until a newline (`\n`)
    /// character is reached.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let _stream = reqwest::get("http://localhost:8080/json-array")
    ///         .await?
    ///         .json_array_stream::<MyTestStructure>(MAX_OBJ_LEN);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_array_stream<'b, T>(
        self,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the response as a JSON array.
    ///
    /// The stream will [`Deserialize`] entries as type `T` with a maximum size of `max_obj_len`
    /// bytes. If `max_obj_len` is [`usize::MAX`], lines will be read until a newline (`\n`)
    /// character is reached.
    ///
    /// `buf_capacity` is the initial capacity of the stream's decoding buffer.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///     const INITIAL_BUF_CAPACITY: usize = 16 * 1024;
    ///
    ///     let _stream = reqwest::get("http://localhost:8080/json-array")
    ///         .await?
    ///         .json_array_stream_with_capacity::<MyTestStructure>(MAX_OBJ_LEN, INITIAL_BUF_CAPACITY);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_array_stream_with_capacity<'b, T>(
        self,
        max_obj_len: usize,
        buf_capacity: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the response as JSON lines (NL/NewLines), where each line contains a JSON object.
    ///
    /// The stream will [`Deserialize`] entries as type `T` with a maximum size of `max_obj_len`
    /// bytes. If `max_obj_len` is [`usize::MAX`], lines will be read until a newline (`\n`)
    /// character is reached.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let _stream = reqwest::get("http://localhost:8080/json-nl")
    ///         .await?
    ///         .json_nl_stream::<MyTestStructure>(MAX_OBJ_LEN);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_nl_stream<'b, T>(
        self,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the response as JSON lines (NL/NewLines), where each line contains a JSON object.
    ///
    /// The stream will [`Deserialize`] entries as type `T` with a maximum size of `max_obj_len`
    /// bytes. If `max_obj_len` is [`usize::MAX`], lines will be read until a `\n` character
    /// is reached.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::{Deserialize, Serialize};
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///     const INITIAL_BUF_CAPACITY: usize = 16 * 1024;
    ///
    ///     let _stream = reqwest::get("http://localhost:8080/json-nl")
    ///         .await?
    ///         .json_nl_stream_with_capacity::<MyTestStructure>(MAX_OBJ_LEN, INITIAL_BUF_CAPACITY);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_nl_stream_with_capacity<'b, T>(
        self,
        max_obj_len: usize,
        buf_capacity: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the response as a JSON array, with [`ReqwestStreamOptions`].
    ///
    /// This is the variant that gives you the observability hooks: see
    /// [`ReqwestStreamOptions::on_error`] and [`ReqwestStreamOptions::on_progress`].
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::{JsonStreamResponse as _, ReqwestStreamOptions};
    /// use serde::Deserialize;
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let _stream = reqwest::get("http://localhost:8080/json-array")
    ///         .await?
    ///         .json_array_stream_with_options::<MyTestStructure>(
    ///             ReqwestStreamOptions::new()
    ///                 .max_obj_len(64 * 1024)
    ///                 .on_error(|err| eprintln!("stream error: {err}")),
    ///         );
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_array_stream_with_options<'b, T>(
        self,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the response as JSON lines (NL/NewLines), with [`ReqwestStreamOptions`].
    ///
    /// This is the variant that gives you the observability hooks: see
    /// [`ReqwestStreamOptions::on_error`] and [`ReqwestStreamOptions::on_progress`].
    fn json_nl_stream_with_options<'b, T>(
        self,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the array at `path` inside a JSON object, skipping the fields around it.
    ///
    /// A response such as `{"result":{"items":[...],"total":10}}` is read with the path
    /// `["result", "items"]`, and its array entries are [`Deserialize`]d as type `T` with a
    /// maximum size of `max_obj_len` bytes each. An entry that does not deserialise as `T` is
    /// yielded as an error and the stream carries on with the next one.
    ///
    /// The path is taken by value, so the stream never borrows it. An array of keys converts
    /// with `.into()`, and so does a single key such as `"items"`, which names an array at the
    /// top level of the object.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::Deserialize;
    ///
    /// #[derive(Debug, Clone, Deserialize)]
    /// struct MyTestStructure {
    ///     some_test_field: String
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let _stream = reqwest::get("http://localhost:8080/json-envelope")
    ///         .await?
    ///         .json_array_stream_at::<MyTestStructure>(["result", "items"].into(), MAX_OBJ_LEN);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_array_stream_at<'b, T>(
        self,
        path: JsonPath,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the array at `path` inside a JSON object, with [`ReqwestStreamOptions`].
    ///
    /// See [`json_array_stream_at`](Self::json_array_stream_at) for the path, and
    /// [`ReqwestStreamOptions::on_error`] and [`ReqwestStreamOptions::on_progress`] for the
    /// observability hooks.
    fn json_array_stream_at_with_options<'b, T>(
        self,
        path: JsonPath,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b;

    /// Streams the array at `path` inside a JSON object, and returns the object around it as a
    /// typed `E`.
    ///
    /// The first value is the stream of the array's entries, [`Deserialize`]d as `T` with a
    /// maximum size of `max_obj_len` bytes each, as [`json_array_stream_at`] yields them. The
    /// second is a future of the envelope: the rest of the object, whatever comes before and
    /// after the array. The array's key is left out of what `E` is read from, so `E` has no
    /// field for it. Objects on the path stay, empty if the array was all they held. The bytes
    /// kept for the envelope count against `max_obj_len`, and past it the stream ends with a
    /// [`MaxLenReachedError`].
    ///
    /// The envelope is complete only once the body has been read to its end, so read the stream
    /// to the end first and then await the future. Awaited first, by the task that holds the
    /// stream, the future never resolves. It fails with one
    /// [`CodecError`] when the stream ended with an error or was dropped before its end, and the
    /// stream's own error carries the cause. It fails with a [`CodecError`] too when the
    /// envelope is not an `E`, and the stream is not affected.
    ///
    /// See [`json_array_stream_at`] for how the path is written. The returned values do not
    /// borrow from `self` or `path`.
    ///
    /// [`json_array_stream_at`]: Self::json_array_stream_at
    /// [`MaxLenReachedError`]: crate::error::StreamBodyKind::MaxLenReachedError
    /// [`CodecError`]: crate::error::StreamBodyKind::CodecError
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use futures::TryStreamExt as _;
    /// use reqwest_streams::JsonStreamResponse as _;
    /// use serde::Deserialize;
    ///
    /// #[derive(Debug, Deserialize)]
    /// struct MyItem {
    ///     some_test_field: String,
    /// }
    ///
    /// // `{"request_id": "abc", "result": {"page": 1, "items": [...]}, "elapsed_ms": 5}`,
    /// // without the `items` field, which arrives as the stream.
    /// #[derive(Debug, Deserialize)]
    /// struct MyEnvelope {
    ///     request_id: String,
    ///     result: MyPage,
    ///     elapsed_ms: u32,
    /// }
    ///
    /// #[derive(Debug, Deserialize)]
    /// struct MyPage {
    ///     page: u32,
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     const MAX_OBJ_LEN: usize = 64 * 1024;
    ///
    ///     let (mut items, envelope) = reqwest::get("http://localhost:8080/json-envelope")
    ///         .await?
    ///         .json_array_stream_with_envelope::<MyEnvelope, MyItem>(
    ///             ["result", "items"].into(),
    ///             MAX_OBJ_LEN,
    ///         );
    ///
    ///     while let Some(item) = items.try_next().await? {
    ///         println!("{item:?}");
    ///     }
    ///
    ///     let envelope = envelope.await?;
    ///     println!("{} on page {}", envelope.request_id, envelope.result.page);
    ///
    ///     Ok(())
    /// }
    /// ```
    fn json_array_stream_with_envelope<E, T>(
        self,
        path: JsonPath,
        max_obj_len: usize,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'static,
        impl Future<Output = StreamBodyResult<E>> + Send + 'static,
    )
    where
        E: for<'de> Deserialize<'de> + Send + 'static,
        T: for<'de> Deserialize<'de> + Send + 'static;

    /// Streams the array at `path` inside a JSON object and returns the object around it, with
    /// [`ReqwestStreamOptions`].
    ///
    /// See [`json_array_stream_with_envelope`](Self::json_array_stream_with_envelope) for the
    /// order in which to read the two, and for how they fail, and
    /// [`ReqwestStreamOptions::on_error`] and [`ReqwestStreamOptions::on_progress`] for the
    /// observability hooks, which report the items.
    fn json_array_stream_with_envelope_with_options<E, T>(
        self,
        path: JsonPath,
        options: ReqwestStreamOptions,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'static,
        impl Future<Output = StreamBodyResult<E>> + Send + 'static,
    )
    where
        E: for<'de> Deserialize<'de> + Send + 'static,
        T: for<'de> Deserialize<'de> + Send + 'static;
}

impl JsonStreamResponse for reqwest::Response {
    fn json_nl_stream<'b, T>(
        self,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        self.json_nl_stream_with_capacity(max_obj_len, INITIAL_CAPACITY)
    }

    fn json_nl_stream_with_capacity<'b, T>(
        self,
        max_obj_len: usize,
        buf_capacity: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        self.json_nl_stream_with_options(
            ReqwestStreamOptions::new()
                .max_obj_len(max_obj_len)
                .buf_capacity(buf_capacity),
        )
    }

    fn json_nl_stream_with_options<'b, T>(
        self,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        observability::decode_response(self, JsonNewLineStreamFormat::new(), options)
    }

    fn json_array_stream<'b, T>(
        self,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        self.json_array_stream_with_capacity(max_obj_len, INITIAL_CAPACITY)
    }

    fn json_array_stream_with_capacity<'b, T>(
        self,
        max_obj_len: usize,
        buf_capacity: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        self.json_array_stream_with_options(
            ReqwestStreamOptions::new()
                .max_obj_len(max_obj_len)
                .buf_capacity(buf_capacity),
        )
    }

    fn json_array_stream_with_options<'b, T>(
        self,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        observability::decode_response(self, JsonArrayStreamFormat::new(), options)
    }

    fn json_array_stream_at<'b, T>(
        self,
        path: JsonPath,
        max_obj_len: usize,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        self.json_array_stream_at_with_options(
            path,
            ReqwestStreamOptions::new().max_obj_len(max_obj_len),
        )
    }

    fn json_array_stream_at_with_options<'b, T>(
        self,
        path: JsonPath,
        options: ReqwestStreamOptions,
    ) -> impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'b
    where
        T: for<'de> Deserialize<'de> + Send + 'b,
    {
        observability::decode_response(self, JsonArrayStreamFormat::at_path(path), options)
    }

    fn json_array_stream_with_envelope<E, T>(
        self,
        path: JsonPath,
        max_obj_len: usize,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'static,
        impl Future<Output = StreamBodyResult<E>> + Send + 'static,
    )
    where
        E: for<'de> Deserialize<'de> + Send + 'static,
        T: for<'de> Deserialize<'de> + Send + 'static,
    {
        self.json_array_stream_with_envelope_with_options(
            path,
            ReqwestStreamOptions::new().max_obj_len(max_obj_len),
        )
    }

    fn json_array_stream_with_envelope_with_options<E, T>(
        self,
        path: JsonPath,
        options: ReqwestStreamOptions,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<T>> + Send + 'static,
        impl Future<Output = StreamBodyResult<E>> + Send + 'static,
    )
    where
        E: for<'de> Deserialize<'de> + Send + 'static,
        T: for<'de> Deserialize<'de> + Send + 'static,
    {
        observability::decode_response_with_envelope(self, path, options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{StreamBodyError, StreamBodyKind};
    use crate::test_client::*;
    use crate::ReqwestStreamOptions;
    use axum::{routing::*, Router};
    use axum_streams::*;
    use futures::stream;
    use futures::TryStreamExt;
    use serde::Serialize;
    use serde_json::json;

    #[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
    struct MyTestStructure {
        some_test_field: String,
        test_arr: Vec<MyChildTest>,
    }

    #[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
    struct MyChildTest {
        test_field: String,
    }

    fn generate_test_structures() -> Vec<MyTestStructure> {
        vec![
            MyTestStructure {
                some_test_field: "TestValue".to_string(),
                test_arr: vec![
                    MyChildTest {
                        test_field: "TestValue1".to_string()
                    },
                    MyChildTest {
                        test_field: "TestValue2".to_string()
                    }
                ]
            };
            100
        ]
    }

    #[tokio::test]
    async fn deserialize_json_array_stream() {
        let test_stream_vec = generate_test_structures();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream::<MyTestStructure>(1024);
        let items: Vec<MyTestStructure> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_check_max_len() {
        let test_stream_vec = generate_test_structures();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream::<MyTestStructure>(10);
        res.try_collect::<Vec<MyTestStructure>>()
            .await
            .expect_err("MaxLenReachedError");
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_check_len_capacity() {
        let test_stream_vec = generate_test_structures();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream_with_capacity::<MyTestStructure>(1024, 50);

        let items: Vec<MyTestStructure> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_nl_stream() {
        let test_stream_vec = generate_test_structures();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_nl(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_nl_stream::<MyTestStructure>(1024);
        let items: Vec<MyTestStructure> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_nl_stream_check_max_len() {
        let test_stream_vec = generate_test_structures();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_nl(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_nl_stream::<MyTestStructure>(10);
        res.try_collect::<Vec<MyTestStructure>>()
            .await
            .expect_err("MaxLenReachedError");
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_primitives_i32() {
        let test_stream_vec: Vec<i32> = (1..=10).collect();

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream::<i32>(1024);
        let items: Vec<i32> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_primitives_string() {
        let test_stream_vec: Vec<String> =
            vec!["hello".into(), "world".into(), r#"has\"quote"#.into()];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream::<String>(1024);
        let items: Vec<String> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_string_with_trailing_backslash() {
        let test_stream_vec = vec![
            MyTestStructure {
                some_test_field: r#"TestValue"\"#.to_string(),
                test_arr: vec![]
            };
            100
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route("/", get(|| async { StreamBodyAs::json_array(test_stream) }));

        let client = TestClient::new(app).await;

        let res = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream::<MyTestStructure>(1024);
        let items: Vec<MyTestStructure> = res.try_collect().await.unwrap();

        assert_eq!(items, test_stream_vec);
    }

    #[tokio::test]
    async fn deserialize_json_array_stream_at_nested_path() {
        let test_stream_vec = generate_test_structures();

        let envelope = json!({
            "request_id": "abc",
            "result": { "page": 1, "items": null, "total": 100 },
            "elapsed_ms": 5
        });
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::json_array_with_envelope(
                    stream::iter(generate_test_structures()),
                    envelope,
                    ["result", "items"],
                )
            }),
        );

        let client = TestClient::new(app).await;

        let items: Vec<MyTestStructure> = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream_at::<MyTestStructure>(["result", "items"].into(), 1024)
            .try_collect()
            .await
            .unwrap();

        assert_eq!(items, test_stream_vec);
    }

    /// A generic caller knows nothing about `R` beyond the trait, so what the stream borrows can
    /// only come from the trait's signature.
    fn at_path<R: JsonStreamResponse>(
        response: R,
        key: &str,
    ) -> impl futures::Stream<Item = StreamBodyResult<i32>> + Send + 'static {
        response.json_array_stream_at::<i32>(key.into(), 1024)
    }

    fn at_path_with_options<R: JsonStreamResponse>(
        response: R,
        key: &str,
    ) -> impl futures::Stream<Item = StreamBodyResult<i32>> + Send + 'static {
        response.json_array_stream_at_with_options::<i32>(
            key.into(),
            ReqwestStreamOptions::new().max_obj_len(1024),
        )
    }

    #[tokio::test]
    async fn json_array_stream_at_outlives_a_temporary_path() {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::json_array_with_envelope(
                    stream::iter(1..=10),
                    json!({ "count": 10, "values": null }),
                    "values",
                )
            }),
        );
        let client = TestClient::new(app).await;

        let items = {
            let key = String::from("values");
            at_path(client.get("/").send().await.unwrap(), key.as_str())
        };
        let items_with_options = {
            let key = String::from("values");
            at_path_with_options(client.get("/").send().await.unwrap(), key.as_str())
        };

        let spawned = tokio::spawn(items.try_collect::<Vec<_>>());
        let spawned_with_options = tokio::spawn(items_with_options.try_collect::<Vec<_>>());

        let expected: Vec<i32> = (1..=10).collect();
        assert_eq!(spawned.await.unwrap().unwrap(), expected);
        assert_eq!(spawned_with_options.await.unwrap().unwrap(), expected);
    }

    #[derive(Debug, Serialize)]
    struct ServerEnvelope {
        request_id: String,
        result: ServerResult,
        elapsed_ms: u32,
    }

    #[derive(Debug, Serialize)]
    struct ServerResult {
        page: u32,
        items: Vec<MyChildTest>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct ClientEnvelope {
        request_id: String,
        result: ClientResult,
        elapsed_ms: u32,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct ClientResult {
        page: u32,
    }

    const ITEMS_PATH: [&str; 2] = ["result", "items"];

    fn child_items() -> Vec<MyChildTest> {
        (1..=10)
            .map(|index| MyChildTest {
                test_field: format!("TestValue{index}"),
            })
            .collect()
    }

    async fn serve_enveloped_items() -> TestClient {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::json_array_with_envelope(
                    stream::iter(child_items()),
                    ServerEnvelope {
                        request_id: "abc".to_string(),
                        result: ServerResult {
                            page: 1,
                            items: Vec::new(),
                        },
                        elapsed_ms: 5,
                    },
                    ITEMS_PATH,
                )
            }),
        );
        TestClient::new(app).await
    }

    #[tokio::test]
    async fn json_array_stream_with_envelope_returns_items_and_envelope() {
        let client = serve_enveloped_items().await;

        let (items, envelope) = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream_with_envelope::<ClientEnvelope, MyChildTest>(
                ITEMS_PATH.into(),
                1024,
            );

        let items: Vec<MyChildTest> = items.try_collect().await.unwrap();
        assert_eq!(items, child_items());
        assert_eq!(
            envelope.await.unwrap(),
            ClientEnvelope {
                request_id: "abc".to_string(),
                result: ClientResult { page: 1 },
                elapsed_ms: 5,
            }
        );
    }

    #[tokio::test]
    async fn json_array_stream_with_envelope_options_apply_to_items() {
        let client = serve_enveloped_items().await;

        let (items, envelope) = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream_with_envelope_with_options::<ClientEnvelope, MyChildTest>(
                ITEMS_PATH.into(),
                ReqwestStreamOptions::new().max_obj_len(10),
            );

        let items_error = items
            .try_collect::<Vec<MyChildTest>>()
            .await
            .expect_err("an item longer than the limit");
        assert_eq!(items_error.kind(), StreamBodyKind::MaxLenReachedError);
        assert_eq!(
            envelope.await.expect_err("the stream failed").kind(),
            StreamBodyKind::CodecError
        );
    }

    #[tokio::test]
    async fn json_array_stream_with_envelope_fails_only_the_future_for_a_foreign_envelope() {
        #[derive(Debug, Deserialize)]
        struct UnrelatedEnvelope {
            _missing_field: String,
        }

        let client = serve_enveloped_items().await;

        let (items, envelope) = client
            .get("/")
            .send()
            .await
            .unwrap()
            .json_array_stream_with_envelope::<UnrelatedEnvelope, MyChildTest>(
                ITEMS_PATH.into(),
                1024,
            );

        let items: Vec<MyChildTest> = items.try_collect().await.unwrap();
        assert_eq!(items, child_items());
        assert_eq!(
            envelope.await.expect_err("not an UnrelatedEnvelope").kind(),
            StreamBodyKind::CodecError
        );
    }

    /// A generic caller knows nothing about `R` beyond the trait, so what the returned pair
    /// borrows can only come from the trait's signature.
    fn with_envelope<R: JsonStreamResponse>(
        response: R,
        key: &str,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<i32>> + Send + 'static,
        impl Future<Output = StreamBodyResult<serde_json::Value>> + Send + 'static,
    ) {
        response.json_array_stream_with_envelope::<serde_json::Value, i32>(key.into(), 1024)
    }

    fn with_envelope_and_options<R: JsonStreamResponse>(
        response: R,
        key: &str,
    ) -> (
        impl futures::Stream<Item = StreamBodyResult<i32>> + Send + 'static,
        impl Future<Output = StreamBodyResult<serde_json::Value>> + Send + 'static,
    ) {
        response.json_array_stream_with_envelope_with_options::<serde_json::Value, i32>(
            key.into(),
            ReqwestStreamOptions::new().max_obj_len(1024),
        )
    }

    #[tokio::test]
    async fn json_array_stream_with_envelope_can_be_spawned_from_generic_code() {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::json_array_with_envelope(
                    stream::iter(1..=10),
                    json!({ "count": 10, "values": null }),
                    "values",
                )
            }),
        );
        let client = TestClient::new(app).await;

        let (items, envelope) = {
            let key = String::from("values");
            with_envelope(client.get("/").send().await.unwrap(), key.as_str())
        };
        let (items_with_options, envelope_with_options) = {
            let key = String::from("values");
            with_envelope_and_options(client.get("/").send().await.unwrap(), key.as_str())
        };

        let spawned = tokio::spawn(async move {
            let items = items.try_collect::<Vec<_>>().await?;
            Ok::<_, StreamBodyError>((items, envelope.await?))
        });
        let spawned_with_options = tokio::spawn(async move {
            let items = items_with_options.try_collect::<Vec<_>>().await?;
            Ok::<_, StreamBodyError>((items, envelope_with_options.await?))
        });

        let expected = ((1..=10).collect::<Vec<i32>>(), json!({ "count": 10 }));
        assert_eq!(spawned.await.unwrap().unwrap(), expected);
        assert_eq!(spawned_with_options.await.unwrap().unwrap(), expected);
    }
}
