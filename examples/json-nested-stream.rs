use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use axum_streams::{
    JsonArrayStreamFormat, JsonArrayWithEnvelopeFrom, StreamBodyAs, StreamBodyFromConfig,
    StreamBodyFromError,
};
use futures::prelude::*;
use reqwest_streams::*;
use serde::{Deserialize, Serialize};
use struct_path::path_segments;
use tokio::net::TcpListener;

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyTestStructure {
    some_test_field: String,
}

/// What the server sends: the items sit at `result.items`, between fields that arrive before
/// and after them.
#[derive(Debug, Serialize)]
struct ServerEnvelope {
    request_id: String,
    result: ServerResult,
    elapsed_ms: u32,
}

#[derive(Debug, Serialize)]
struct ServerResult {
    page: u32,
    /// Replaced by the streamed array, so it is left empty here.
    items: Vec<MyTestStructure>,
}

/// What the client reads of the same response: the envelope without the `items` field, which
/// arrives as the stream.
#[derive(Debug, Deserialize)]
struct ClientEnvelope {
    request_id: String,
    result: ClientResult,
    elapsed_ms: u32,
}

#[derive(Debug, Deserialize)]
struct ClientResult {
    page: u32,
}

/// What an upload carries around its items.
#[derive(Debug, Serialize, Deserialize)]
struct UploadEnvelope {
    request_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct IngestSummary {
    count: usize,
    request_id: String,
}

/// Checked against `ServerEnvelope` at compile time, so renaming a field there breaks this
/// line instead of the requests at runtime.
const ITEMS_PATH: [&str; 2] = path_segments!(ServerEnvelope::result.items);

fn source_test_stream() -> impl Stream<Item = MyTestStructure> {
    stream::iter((1..=5).map(|index| MyTestStructure {
        some_test_field: format!("TestValue{index}"),
    }))
}

async fn envelope() -> impl axum::response::IntoResponse {
    StreamBodyAs::json_array_with_envelope(
        source_test_stream(),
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
}

async fn ingest(
    JsonArrayWithEnvelopeFrom {
        mut items,
        envelope,
    }: JsonArrayWithEnvelopeFrom<UploadEnvelope, MyTestStructure>,
) -> Result<Json<IngestSummary>, StreamBodyFromError> {
    let mut count = 0;
    while items.try_next().await?.is_some() {
        count += 1;
    }

    let envelope = envelope.await?;
    Ok(Json(IngestSummary {
        count,
        request_id: envelope.request_id,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    println!("Listening on {}", addr);

    let svc = Router::new()
        .route("/envelope", get(envelope))
        .route("/ingest", post(ingest))
        .layer(Extension(StreamBodyFromConfig::new(
            JsonArrayStreamFormat::at_path(ITEMS_PATH),
        )));

    tokio::spawn(async move {
        axum::serve(listener, svc).await.expect("server error");
    });

    println!("Requesting the items at result.items and the envelope around them");
    let response = reqwest::get(format!("http://{addr}/envelope")).await?;
    let (mut items, envelope) = response
        .json_array_stream_with_envelope::<ClientEnvelope, MyTestStructure>(
            ITEMS_PATH.into(),
            1024,
        );

    // The items are handled as they arrive. The envelope is complete only once the body has
    // been read to its end, so it is awaited after them.
    while let Some(item) = items.try_next().await? {
        println!("{item:?}");
    }
    let envelope = envelope.await?;
    println!(
        "request {}, page {}, took {} ms",
        envelope.request_id, envelope.result.page, envelope.elapsed_ms
    );

    println!("Uploading the items at result.items inside an envelope");
    let summary: IngestSummary = reqwest::Client::new()
        .post(format!("http://{addr}/ingest"))
        .json_array_stream_body_with_envelope(
            UploadEnvelope {
                request_id: "def".to_string(),
            },
            ITEMS_PATH,
            source_test_stream(),
        )
        .send()
        .await?
        .json()
        .await?;
    println!(
        "received {} items for request {}",
        summary.count, summary.request_id
    );

    Ok(())
}
