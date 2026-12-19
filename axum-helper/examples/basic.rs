use axum::{Router, routing::get};
use axum_helper::{AppError, AppResult, health_router};

async fn hello() -> AppResult<String> {
    Ok("Hello from axum-helper".to_string())
}

async fn fail() -> AppResult<String> {
    Err(AppError::bad_request("something went wrong"))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .route("/fail", get(fail))
        .merge(health_router());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
