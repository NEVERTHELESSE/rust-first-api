use axum::Json;

#[derive(Deserialize)]
pub struct UserData {
    pub name: String,
    pub email: String,
}

pub async fn about(Json(data): Json<UserData>) -> (StatusCode, Json<UserResponse>) {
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
