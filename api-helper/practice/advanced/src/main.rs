use axum::{extract::State, routing::{get, post}, Json, Router};
use api_helper::{created, ok, ApiError, ApiResult, AppState};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Store { items: Arc<Mutex<Vec<String>>> }

async fn add(State(store): State<Store>, Json(p): Json<serde_json::Value>) -> axum::response::Response {
    let text = p.get("text").and_then(|v| v.as_str()).unwrap_or("empty").to_string();
    store.items.lock().unwrap_or_else(|e| e.into_inner()).push(text.clone());
    created(serde_json::json!({"added": text}))
}

async fn list(State(store): State<Store>) -> Json<Vec<String>> {
    ok(store.items.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

async fn count(State(store): State<Store>) -> ApiResult<Json<usize>> {
    let n = store.items.lock().unwrap_or_else(|e| e.into_inner()).len();
    if n == 0 { return Err(ApiError::not_found("no items")); }
    Ok(Json(n))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/items", get(list).post(add))
        .route("/count", get(count))
        .with_state(Store::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3015").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
