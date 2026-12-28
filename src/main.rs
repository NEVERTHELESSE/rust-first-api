use axum::{Json, Router, routing::get};
use serde::Serialize;
use tokio::net::TcpListener;

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

async fn home() -> Json<Message> {
    Json(Message {
        message: "Hello from Rust API!",
    })
}
async fn about() -> Json<Message> {
    Json(Message {
        message: "Hello from about api!",
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/about", get(about));

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on port 3000");

    axum::serve(listener, app).await.unwrap();
}
