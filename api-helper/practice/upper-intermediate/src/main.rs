use axum::{extract::Path, routing::get, Json, Router};
use api_helper::{ApiError, ApiResult, ok};

async fn item(Path(id): Path<u32>) -> ApiResult<Json<serde_json::Value>> {
    if id == 0 {
        return Err(ApiError::not_found("missing"));
    }
    Ok(ok(serde_json::json!({"id": id})))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/item/{id}", get(item));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3014").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
