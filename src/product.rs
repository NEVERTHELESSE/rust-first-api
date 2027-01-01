use axum::Json;

use serde::Serialize;

#[derive(Serialize)]
pub struct ProductResponse {
    pub title: String,
    pub category: String,
    pub id: u64,
}

pub async fn product() -> Json<ProductResponse> {
    Json(ProductResponse {
        title: "ball".to_string(),
        category: "sport".to_string(),
        id: 34,
    })
}
