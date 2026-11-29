use axum::routing::{get, post};
use axum::{Extension, Router};
use axum_streams::{StreamBodyAs, StreamBodyFromConfig, TextStreamFrom};
use futures::prelude::*;
use reqwest_streams::*;
use tokio::net::TcpListener;

fn source_lines() -> impl Stream<Item = String> {
    stream::iter((1..=5).map(|index| format!("line {index}")))
}

async fn lines() -> impl axum::response::IntoResponse {
    StreamBodyAs::new(
        TextStreamFormat::new().with_delimiter("\n"),
        source_lines().map(Ok::<_, axum::Error>),
    )
}

async fn ingest(mut lines: TextStreamFrom) -> String {
    let mut count = 0;
    while let Some(line) = lines.next().await {
        line.expect("the line must be valid UTF-8");
        count += 1;
    }
    format!("received {count} lines")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    println!("Listening on {}", addr);

    let svc = Router::new()
        .route("/lines", get(lines))
        .route("/ingest", post(ingest))
        .layer(Extension(StreamBodyFromConfig::new(
            TextStreamFormat::new().with_delimiter("\n"),
        )));

    tokio::spawn(async move {
        axum::serve(listener, svc).await.expect("server error");
    });

    println!("Requesting text");
    let lines: Vec<String> = reqwest::get(format!("http://{addr}/lines"))
        .await?
        .text_stream(TextStreamFormat::new().with_delimiter("\n"), 1024)
        .try_collect()
        .await?;
    println!("{lines:#?}");

    println!("Uploading text");
    let response = reqwest::Client::new()
        .post(format!("http://{addr}/ingest"))
        .text_stream_body(TextStreamFormat::new().with_delimiter("\n"), source_lines())
        .send()
        .await?;
    println!("{}", response.text().await?);

    Ok(())
}
