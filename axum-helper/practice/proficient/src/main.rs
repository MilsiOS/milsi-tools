use axum::{routing::get, Router};
use axum_helper::{health_router, json_error, AppError};
use axum::http::StatusCode;

async fn teapot() -> Result<&'static str, AppError> {
    Err(AppError::new(StatusCode::IM_A_TEAPOT, "short and stout"))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/teapot", get(teapot))
        .merge(health_router())
        .fallback(|| async { json_error(StatusCode::NOT_FOUND, "no route") });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3006").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
