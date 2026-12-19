use axum::{extract::State, routing::{get, post}, Json, Router};
use api_helper::{created, ok, ApiError, ApiResult, AppState};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Store { items: Arc<Mutex<Vec<(u64, String)>>> }

async fn add(State(store): State<Store>, Json(p): Json<serde_json::Value>) -> axum::response::Response {
    let text = p.get("text").and_then(|v| v.as_str()).unwrap_or("empty").to_string();
    let mut list = store.items.lock().unwrap_or_else(|e| e.into_inner());
    let id = list.len() as u64 + 1;
    list.push((id, text.clone()));
    created(serde_json::json!({"id": id, "text": text}))
}

async fn list(State(store): State<Store>) -> Json<Vec<(u64, String)>> {
    ok(store.items.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

async fn one(
    State(store): State<Store>,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> ApiResult<Json<String>> {
    let list = store.items.lock().unwrap_or_else(|e| e.into_inner());
    list.iter().find(|(i, _)| *i == id).map(|(_, t)| Json(t.clone()))
        .ok_or_else(|| ApiError::not_found("item not found"))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/items", get(list).post(add))
        .route("/items/{id}", get(one))
        .with_state(Store::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3016").await.unwrap();
    println!("api on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
