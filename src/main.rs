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

use axum::{Json, Router, routing::get};
use serde::Serialize;
use std::net::SocketAddr;

// use serde::Serialize;

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

async fn home() -> Json<Message> {
    Json(Message {
        message: "Hello from home page",
    })
}
async fn about() -> Json<Message> {
    Json(Message {
        message: "Hello from about page",
    })
}

// async fn home() -> Json<Message> {
//     Json(Message {
//         message: "Hello from Rust API!",
//     })
// }

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/about", get(about));

    // Render provides the port through PORT
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "80".to_string())
        .parse()
        .expect("Invalid PORT");

    // Listen on all network interfaces
    let address = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("Failed to bind");

    println!("Server running on {}", address);

    axum::serve(listener, app).await.expect("Server error");
}
