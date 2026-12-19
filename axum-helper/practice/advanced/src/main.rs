use axum::{extract::State, routing::get, Json, Router};
use axum_helper::AppResult;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Hits {
    count: Arc<Mutex<u64>>,
}

async fn hit(State(hits): State<Hits>) -> AppResult<Json<u64>> {
    let mut n = hits.count.lock().unwrap_or_else(|e| e.into_inner());
    *n += 1;
    Ok(Json(*n))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/hit", get(hit)).with_state(Hits::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3005").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
