use axum::{routing::get, Json, Router};
use api_helper::{ok, api_router};

async fn hello() -> Json<String> {
    ok("hello".to_string())
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3010").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
