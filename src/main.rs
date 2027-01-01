mod home;
mod product;
use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use bcrypt::{DEFAULT_COST, hash};

use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Serialize)]
struct UserResponse {
    id: u64,
    username: String,
    email: String,
    password: String,
}
#[derive(Deserialize)]
struct UserData {
    username: String,
    email: String,
    password: String,
}

async fn about(Json(data): Json<UserData>) -> (StatusCode, Json<UserResponse>) {
    // let crypt_password: String = hash(data.password, DEFAULT_COST).unwrap();
    let crypt_password: String = hash(data.password, DEFAULT_COST).unwrap();
    let user = UserResponse {
        id: 1,
        username: data.username,
        email: data.email,
        password: crypt_password,
    };
    (StatusCode::CREATED, Json(user))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home::home))
        .route("/about", post(about))
        .route("/product", get(product::product));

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
