use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

// use serde::Serialize;

#[derive(Serialize)]
struct Message {
    message: &'static str,
}
#[derive(Serialize)]
struct UserResponse {
    id: u64,
    username: String,
    email: String,
}
#[derive(Serialize)]
struct ProductResponse {
    title: String,
    category: String,
    id: u64,
}

#[derive(Deserialize)]
struct UserData {
    name: String,
    email: String,
}

async fn product() -> Json<ProductResponse> {
    Json(ProductResponse {
        title: "ball".to_string(),
        category: "sport".to_string(),
        id: 34,
    })
}

async fn home() -> Json<Message> {
    Json(Message {
        message: "Hello coming from home page",
    })
}

async fn about(Json(data): Json<UserData>) -> (StatusCode, Json<UserResponse>) {
    print!("data received");
    print!("Name: {}", data.name);
    print!("Email: {}", data.email);

    let user = UserResponse {
        id: 1,
        username: data.name,
        email: data.email,
    };
    (StatusCode::CREATED, Json(user))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/about", post(about))
        .route("/product", get(product));

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "80".to_string())
        .parse()
        .expect("Invalid PORT");
    // let port: u16 = 8000;

    // Listen on all network interfaces
    let address = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("Failed to bind");

    println!("Server running on {}", address);

    axum::serve(listener, app).await.expect("Server error");
}
