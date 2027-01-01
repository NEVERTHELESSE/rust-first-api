use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct Message {
    pub message: &'static str,
}

pub async fn home() -> Json<Message> {
    Json(Message {
        message: "Hello coming from home page",
    })
}
