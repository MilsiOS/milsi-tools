use axum::{routing::get, Router};
use axum_helper::{json_error, AppError, AppResult};
use axum::http::StatusCode;

async fn fail() -> AppResult<String> {
    Err(AppError::bad_request("bad input"))
}

async fn raw() -> axum::response::Response {
    json_error(StatusCode::NOT_FOUND, "nothing here")
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/fail", get(fail)).route("/raw", get(raw));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3002").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
