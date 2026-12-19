use axum::{extract::Path, routing::get, Router};
use axum_helper::{AppError, AppResult};

async fn user(Path(id): Path<u32>) -> AppResult<String> {
    if id == 0 {
        return Err(AppError::not_found("user not found"));
    }
    Ok(format!("user {}", id))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/user/{id}", get(user));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
