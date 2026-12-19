use axum::{routing::get, Json, Router};
use axum_helper::{json_with_status, AppResult};
use axum::http::StatusCode;

async fn hello() -> AppResult<String> {
    Ok("hello".to_string())
}

async fn created() -> axum::response::Response {
    json_with_status(StatusCode::CREATED, serde_json::json!({"ok": true}))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello)).route("/created", get(created));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
