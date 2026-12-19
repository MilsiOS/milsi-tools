use axum::{routing::get, Json, Router};
use api_helper::{ApiError, ApiResult};

async fn maybe() -> ApiResult<Json<String>> {
    Err(ApiError::bad_request("nope"))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/maybe", get(maybe));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3012").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
