use axum::{routing::get, Router};
use axum_helper::health_router;

#[tokio::main]
async fn main() {
    let app = Router::new().merge(health_router());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("health on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
