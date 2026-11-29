use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use axum_streams::{
    JsonArrayStreamFormat, JsonArrayStreamFrom, StreamBodyAs, StreamBodyFromConfig,
};
use futures::prelude::*;
use reqwest_streams::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::net::TcpListener;

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyTestStructure {
    some_test_field: String,
}

fn source_test_stream() -> impl Stream<Item = MyTestStructure> {
    stream::iter((1..=5).map(|index| MyTestStructure {
        some_test_field: format!("TestValue{index}"),
    }))
}

const ITEMS_PATH: [&str; 2] = ["result", "items"];

async fn envelope() -> impl axum::response::IntoResponse {
    StreamBodyAs::json_array_with_envelope(
        source_test_stream(),
        json!({
            "request_id": "abc",
            "result": { "page": 1, "items": null },
            "elapsed_ms": 5
        }),
        ITEMS_PATH,
    )
}

async fn ingest(mut items: JsonArrayStreamFrom<MyTestStructure>) -> Json<usize> {
    let mut count = 0;
    while let Some(item) = items.next().await {
        item.expect("the item must deserialise");
        count += 1;
    }
    Json(count)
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

    println!("Requesting the array at result.items");
    let items: Vec<MyTestStructure> = reqwest::get(format!("http://{addr}/envelope"))
        .await?
        .json_array_stream_at(ITEMS_PATH.into(), 1024)
        .try_collect()
        .await?;
    println!("{items:#?}");

    println!("Uploading the array at result.items");
    let count: usize = reqwest::Client::new()
        .post(format!("http://{addr}/ingest"))
        .json_array_stream_body_with_envelope(
            json!({ "request_id": "abc" }),
            ITEMS_PATH,
            source_test_stream(),
        )
        .send()
        .await?
        .json()
        .await?;
    println!("received {count} items");

    Ok(())
}
