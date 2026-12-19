use axum::{routing::{get, post}, Json, Router};
use axum_helper::{AppError, AppResult};
use serde_json::Value;

async fn echo(Json(payload): Json<Value>) -> AppResult<Json<Value>> {
    let text = payload.get("text").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::bad_request("missing text"))?;
    Ok(Json(serde_json::json!({"echo": text})))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/echo", post(echo));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3004").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
