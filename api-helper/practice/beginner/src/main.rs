use axum::{routing::get, Json, Router};
use api_helper::{created, ok};

async fn item() -> Json<serde_json::Value> {
    ok(serde_json::json!({"id": 1}))
}

async fn make() -> axum::response::Response {
    created(serde_json::json!({"id": 2}))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/item", get(item)).route("/make", get(make));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3011").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
