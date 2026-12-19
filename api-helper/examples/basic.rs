use api_helper::{ApiError, ApiResult, AppState, created, ok};
use axum::{Json, Router, extract::State, routing::get};

async fn hello() -> Json<String> {
    ok("Hello from api-helper".to_string())
}

async fn create() -> axum::response::Response {
    created(serde_json::json!({ "id": 1 }))
}

async fn fail() -> ApiResult<Json<String>> {
    Err(ApiError::bad_request("invalid input"))
}

async fn show_state(State(state): State<AppState>) -> Json<serde_json::Value> {
    state.set("visits", serde_json::json!(1));
    ok(serde_json::json!({ "visits": state.get("visits") }))
}

#[tokio::main]
async fn main() {
    let shared = AppState::new();
    let app = Router::new()
        .route("/hello", get(hello))
        .route("/create", get(create))
        .route("/fail", get(fail))
        .route("/state", get(show_state))
        .route("/health", get(|| async { "ok" }))
        .with_state(shared);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
