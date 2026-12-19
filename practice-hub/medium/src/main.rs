use axum::{extract::State, routing::get, Json, Router};
use axum_helper::AppError;
use color_helper::{bold, cyan, green};
use input_helper::input;
use milsi_config::Config;
use reqwest_helper::fetch_json;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Note {
    id: u64,
    text: String,
}

#[derive(Clone, Debug, Default)]
struct AppState {
    notes: std::sync::Arc<std::sync::Mutex<Vec<Note>>>,
}

impl AppState {
    fn add(&self, text: String) -> Note {
        let mut list = self.notes.lock().unwrap_or_else(|e| e.into_inner());
        let note = Note { id: list.len() as u64 + 1, text };
        list.push(note.clone());
        note
    }

    fn all(&self) -> Vec<Note> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

async fn list_notes(State(state): State<AppState>) -> Json<Vec<Note>> {
    Json(state.all())
}

async fn add_note(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<Note>, AppError> {
    let text = payload
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::bad_request("missing 'text'"))?;
    if text.trim().is_empty() {
        return Err(AppError::bad_request("text cannot be empty"));
    }
    Ok(Json(state.add(text.to_string())))
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let config = Config::new();
    let port: u16 = config
        .get_i64("PORT")
        .and_then(|v| u16::try_from(v).ok())
        .unwrap_or(3000);

    let state = AppState::default();
    let app = Router::new()
        .route("/notes", get(list_notes).post(add_note))
        .route("/health", get(health))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("{}", bold(&format!("notes API on http://{}", addr)));
    println!("{}", cyan("POST /notes {\"text\": \"...\"} | GET /notes"));

    let client = reqwest::Client::new();
    let url = format!("http://{}/health", addr);
    match fetch_json::<serde_json::Value>(&client, &url).await {
        Ok(_) => println!("{}", green("health check passed")),
        Err(e) => println!("server not up yet: {}", e),
    }

    let _ = input("Press Enter to start the server...");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port");
    axum::serve(listener, app).await.expect("server failed");
}
