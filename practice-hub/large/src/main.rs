use axum::{extract::State, routing::get, Json, Router};
use api_helper::{created, ok, ApiError, ApiResult};
use color_helper::{bold, cyan, green, red, yellow};
use input_helper::{input_int_loop, input_required, input_yes_no};
use milsi_config::Config;
use reqwest_helper::fetch_json;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Task {
    id: usize,
    title: String,
    done: bool,
}

#[derive(Clone, Debug, Default)]
struct Shared {
    tasks: Arc<Mutex<Vec<Task>>>,
}

impl Shared {
    fn add(&self, title: String) -> Task {
        let mut list = self.tasks.lock().unwrap_or_else(|e| e.into_inner());
        let task = Task { id: list.len() + 1, title, done: false };
        list.push(task.clone());
        task
    }

    fn all(&self) -> Vec<Task> {
        self.tasks.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn toggle(&self, id: usize) -> Option<Task> {
        let mut list = self.tasks.lock().unwrap_or_else(|e| e.into_inner());
        let task = list.iter_mut().find(|t| t.id == id)?;
        task.done = !task.done;
        Some(task.clone())
    }
}

async fn list_tasks(State(shared): State<Shared>) -> Json<Vec<Task>> {
    ok(shared.all())
}

async fn add_task(
    State(shared): State<Shared>,
    Json(payload): Json<serde_json::Value>,
) -> axum::response::Response {
    let title = match payload.get("title").and_then(|v| v.as_str()) {
        Some(t) if !t.trim().is_empty() => t.to_string(),
        _ => return axum_helper::json_error(axum::http::StatusCode::BAD_REQUEST, "title is required"),
    };
    created(shared.add(title))
}

async fn toggle_task(
    State(shared): State<Shared>,
    axum::extract::Path(id): axum::extract::Path<usize>,
) -> ApiResult<Json<Task>> {
    shared.toggle(id).map(Json).ok_or_else(|| ApiError::not_found("task not found"))
}

async fn demo_handler() -> Json<String> {
    ok("demo ok".to_string())
}

fn load_config() -> Config {
    let mut cfg = Config::load("config.toml").unwrap_or_else(|_| Config::new());
    cfg.apply_defaults(&[
        ("app", milsi_config::Value::Str("Task Board".into())),
        ("port", milsi_config::Value::Int(3000)),
        ("welcome", milsi_config::Value::Str("Hello".into())),
    ]);
    cfg
}

#[tokio::main]
async fn main() {
    let cfg = load_config();
    let app_name = cfg.get_str("app").unwrap_or_default();
    let welcome = cfg.get_str("welcome").unwrap_or_default();
    let port: u16 = cfg
        .get_i64("port")
        .and_then(|v| u16::try_from(v).ok())
        .unwrap_or(3000);
    let debug = cfg.get_bool("debug").unwrap_or(false);

    println!("{}", bold(&app_name));
    println!("{}", cyan(&welcome));
    if debug {
        println!("{}", yellow("debug mode is on"));
    }

    let user = input_required("Your name: ");
    let _ = input_int_loop("Pick a number: ");
    if input_yes_no("Start the server? (yes/no): ") {
        println!("{}", green(&format!("Starting, {}...", user)));
    } else {
        println!("{}", red("Cancelled."));
        return;
    }

    let shared = Shared::default();
    let app = Router::new()
        .route("/tasks", get(list_tasks).post(add_task))
        .route("/tasks/{id}", get(toggle_task))
        .route("/demo", get(demo_handler))
        .route("/health", get(|| async { "ok" }))
        .with_state(shared);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let client = reqwest::Client::new();
    let url = format!("http://{}/health", addr);
    match fetch_json::<serde_json::Value>(&client, &url).await {
        Ok(_) => println!("{}", green("server already running")),
        Err(_) => println!("{}", yellow("server is not up yet — starting it")),
    }

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port");
    println!("{}", bold(&format!("listening on http://{}", addr)));
    axum::serve(listener, app).await.expect("server failed");
}
