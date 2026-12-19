use axum::{extract::State, routing::{get, post}, Json, Router};
use api_helper::{api_router, ok, AppState};

async fn set(State(state): State<AppState>, Json(p): Json<serde_json::Value>) -> Json<serde_json::Value> {
    let key = p.get("key").and_then(|v| v.as_str()).unwrap_or("key");
    state.set(key, p.get("value").cloned().unwrap_or(serde_json::Value::Null));
    ok(serde_json::json!({"saved": key}))
}

async fn get(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok(serde_json::json!({"value": state.get("key")}))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/set", post(set))
        .route("/get", get(get))
        .merge(api_router())
        .with_state(AppState::new());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3013").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
