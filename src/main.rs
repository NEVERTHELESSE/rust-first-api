// use axum::{Json, Router, routing::get};
// use serde::Serialize;
// use tokio::net::TcpListener;

// #[derive(Serialize)]
// struct Message {
//     message: &'static str,
// }

// async fn home() -> Json<Message> {
//     Json(Message {
//         message: "Hello from Rust API!",
//     })
// }
// async fn about() -> Json<Message> {
//     Json(Message {
//         message: "Hello from about api!",
//     })
// }

// #[tokio::main]
// async fn main() {
//     let app = Router::new()
//         .route("/", get(home))
//         .route("/about", get(about));

//     let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

//     println!("Server running on port 3000");

//     axum::serve(listener, app).await.unwrap();
// }

use axum::{Router, routing::get};
use std::net::SocketAddr;
use tokio::net::TcpListener;

async fn home() -> &'static str {
    "Rust API is running!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(home));

    // Render provides the port through PORT
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("Invalid PORT");

    // Listen on all network interfaces
    let address = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = TcpListener::bind(address)
        .await
        .expect("Failed to bind port");

    println!("Server running on {}", address);

    axum::serve(listener, app).await.expect("Server failed");
}
