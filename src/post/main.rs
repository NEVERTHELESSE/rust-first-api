use axum::{
    Json, Router,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

#[derive(Deserialize, Serialize)]
struct User {
    username: String,
    email: String,
}

async fn home() -> Json<Message> {
    Json(Message {
        message: "Hello from Rust API!",
    })
}

async fn about() -> Json<Message> {
    Json(Message {
        message: "Welcome to my Rust backend!",
    })
}

// POST request
async fn create_user(Json(user): Json<User>) -> Json<User> {
    Json(user)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/about", get(about))
        .route("/users", post(create_user));

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on port 3000");

    axum::serve(listener, app).await.unwrap();
}
