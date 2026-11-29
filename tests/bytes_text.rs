#![cfg(feature = "bytes")]

//! The bytes and text wiring against a real `axum-streams` server, in both directions.
//!
//! Framing is tested in `http-streams-core`; what is checked here is that the format, the
//! length limit and the `Content-Type` reach it through this crate's extension traits.

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderMap};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use axum_streams::{BytesStreamFrom, StreamBodyAs, StreamBodyFromConfig};
use bytes::Bytes;
use futures::{stream, StreamExt, TryStreamExt};
use reqwest_streams::{
    BytesStreamFormat, BytesStreamRequest, BytesStreamResponse, ReqwestStreamOptions,
};

/// Serves `app` on an ephemeral port and returns its base URL.
async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // A streamed upload is what the default body limit exists to stop.
    let app = app.layer(DefaultBodyLimit::disable());
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

const RECORDS: [&[u8]; 3] = [b"one", &[0x00, 0xff, 0xfe], b"three"];

#[tokio::test]
async fn delimited_bytes_are_decoded_end_to_end() {
    let app = Router::new().route(
        "/",
        get(|| async {
            StreamBodyAs::bytes(
                BytesStreamFormat::new().with_delimiter("\n"),
                stream::iter(RECORDS),
            )
        }),
    );
    let base = serve(app).await;

    let records: Vec<Bytes> = reqwest::get(&base)
        .await
        .unwrap()
        .bytes_frames_stream(BytesStreamFormat::new().with_delimiter("\n"), 1024)
        .try_collect()
        .await
        .unwrap();

    assert_eq!(records, RECORDS.map(Bytes::from_static));
}

#[tokio::test]
async fn undelimited_bytes_arrive_in_frames_of_max_obj_len() {
    let app = Router::new().route(
        "/",
        get(|| async {
            StreamBodyAs::bytes(BytesStreamFormat::new(), stream::iter([b"abcdefgh"]))
        }),
    );
    let base = serve(app).await;

    let frames: Vec<Bytes> = reqwest::get(&base)
        .await
        .unwrap()
        .bytes_frames_stream_with_options(
            BytesStreamFormat::new(),
            ReqwestStreamOptions::new().max_obj_len(3),
        )
        .try_collect()
        .await
        .unwrap();

    assert_eq!(
        frames,
        [
            Bytes::from_static(b"abc"),
            Bytes::from_static(b"def"),
            Bytes::from_static(b"gh")
        ]
    );
}

/// What the server saw of an upload.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct Received {
    content_type: String,
    records: Vec<Vec<u8>>,
}

async fn receive_bytes(headers: HeaderMap, mut records: BytesStreamFrom) -> Json<Received> {
    let content_type = headers[header::CONTENT_TYPE].to_str().unwrap().to_string();
    let mut received = Vec::new();
    while let Some(record) = records.next().await {
        received.push(record.expect("no record may fail").to_vec());
    }
    Json(Received {
        content_type,
        records: received,
    })
}

#[tokio::test]
async fn a_bytes_body_is_received_by_the_axum_extractor() {
    let app = Router::new()
        .route("/ingest", post(receive_bytes))
        .layer(Extension(StreamBodyFromConfig::new(
            BytesStreamFormat::new().with_delimiter("\n"),
        )));
    let base = serve(app).await;

    let received: Received = reqwest::Client::new()
        .post(format!("{base}/ingest"))
        .bytes_stream_body(
            BytesStreamFormat::new().with_delimiter("\n"),
            stream::iter(RECORDS),
        )
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    assert_eq!(
        received,
        Received {
            content_type: "application/octet-stream".into(),
            records: RECORDS.map(<[u8]>::to_vec).to_vec(),
        }
    );
}

#[cfg(feature = "text")]
mod text {
    use super::*;
    use axum_streams::TextStreamFrom;
    use reqwest_streams::{TextStreamFormat, TextStreamRequest, TextStreamResponse};

    const LINES: [&str; 3] = ["alpha", "bêta ✓", "gamma"];

    #[tokio::test]
    async fn delimited_text_is_decoded_end_to_end() {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    TextStreamFormat::new().with_delimiter("\n"),
                    stream::iter(LINES.map(String::from)).map(Ok::<_, axum::Error>),
                )
            }),
        );
        let base = serve(app).await;

        let lines: Vec<String> = reqwest::get(&base)
            .await
            .unwrap()
            .text_stream(TextStreamFormat::new().with_delimiter("\n"), 1024)
            .try_collect()
            .await
            .unwrap();

        assert_eq!(lines, LINES);
    }

    #[tokio::test]
    async fn text_decoding_honours_the_options_limit() {
        let app = Router::new().route(
            "/",
            get(|| async { StreamBodyAs::text(stream::iter(["abcdefgh".to_string()])) }),
        );
        let base = serve(app).await;

        let frames: Vec<String> = reqwest::get(&base)
            .await
            .unwrap()
            .text_stream_with_options(
                TextStreamFormat::new(),
                ReqwestStreamOptions::new().max_obj_len(4),
            )
            .try_collect()
            .await
            .unwrap();

        assert_eq!(frames, ["abcd", "efgh"]);
    }

    async fn receive_text(mut lines: TextStreamFrom) -> Json<Vec<String>> {
        let mut received = Vec::new();
        while let Some(line) = lines.next().await {
            received.push(line.expect("no line may fail"));
        }
        Json(received)
    }

    /// The extractor accepts only `text/plain`, so a successful upload proves the format's
    /// `Content-Type` was sent.
    #[tokio::test]
    async fn a_text_body_is_received_by_the_axum_extractor() {
        let app = Router::new()
            .route("/ingest", post(receive_text))
            .layer(Extension(StreamBodyFromConfig::new(
                TextStreamFormat::new().with_delimiter("\n"),
            )));
        let base = serve(app).await;

        let received: Vec<String> = reqwest::Client::new()
            .post(format!("{base}/ingest"))
            .text_stream_body(
                TextStreamFormat::new().with_delimiter("\n"),
                stream::iter(LINES.map(String::from)),
            )
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();

        assert_eq!(received, LINES);
    }
}
