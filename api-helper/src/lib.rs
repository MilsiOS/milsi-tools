//! Build a JSON API with Axum and Tokio.
//!
//! Use [`Api`] to start a service or [`api_router`] to add a health check and
//! a JSON fallback to an existing Axum app.
//!
//! # Where to start
//!
//! Add `api-helper` and Tokio with the `macros` and `rt-multi-thread` features
//! to your project. Save this example as `src/main.rs` and run `cargo run`.
//!
//! ```no_run
//! use api_helper::{Api, json, ok};
//!
//! #[tokio::main]
//! async fn main() -> std::io::Result<()> {
//!     Api::new()
//!         .get("/hello", ok(json!({ "message": "Hello!" })))
//!         .serve("127.0.0.1:3000")
//!         .await
//! }
//! ```
//!
//! Open `http://127.0.0.1:3000/hello` to receive `{"message":"Hello!"}`.
//! The built-in `GET /health` returns the plain text `ok`. An unknown path
//! returns HTTP 404 with `{"error":"route not found"}`.
//!
//! # Groups of functions
//!
//! - Register routes with [`Api::new`], [`Api::get`] and [`Api::post`].
//! - Share data with [`Api::set`], [`State`] and [`AppState`].
//! - Read a JSON body with [`Json`] and build a [`Value`] with [`json!`].
//! - Return a response with [`ok`], [`created`], [`ApiResult`] or [`ApiError`].
//! - Start the server with [`Api::serve`] or customize it with [`Api::into_router`].
//! - Request JSON from another service with [`fetch_json`].
//! - Find hashing and comparison helpers in [`security`].
//!
//! # Handling requests and errors
//!
//! Use a fixed response for static data. To validate a request, pass an async
//! handler that returns [`ApiResult`]. This example accepts a JSON object and
//! returns HTTP 400 with `{"error":"name is required"}` if the name is missing,
//! blank or not a string.
//!
//! ```
//! use api_helper::{Api, ApiError, ApiResult, Json, Value, json, ok};
//!
//! async fn greet(Json(body): Json<Value>) -> ApiResult<Json<Value>> {
//!     let name = body["name"].as_str().unwrap_or_default().trim();
//!     if name.is_empty() {
//!         return Err(ApiError::bad_request("name is required"));
//!     }
//!     Ok(ok(json!({ "message": format!("Hello, {name}!") })))
//! }
//!
//! let app = Api::new().post("/greet", greet);
//! # #[tokio::main]
//! # async fn check() {
//! #     let response = greet(Json(json!({"name":"Ada"}))).await.unwrap();
//! #     assert_eq!(response.0, json!({"message":"Hello, Ada!"}));
//! #     let error = greet(Json(json!({"name":" "}))).await.unwrap_err();
//! #     assert_eq!(error.status().as_u16(), 400);
//! # }
//! # check();
//! ```
//!
//! Send `{"name":"Ada"}` with `Content-Type: application/json` to receive
//! `{"message":"Hello, Ada!"}`. Axum rejects malformed JSON before calling the
//! handler, so those errors use Axum's response format.

mod api;
pub mod security;

pub use api::Api;
pub use axum::{Json, extract::State};
pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};
pub use serde_json::{Value, json};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::sync::Arc;

/// A handler result whose error becomes a JSON response.
///
/// Use `ApiResult<Json<T>>` when the success case returns [`ok`].
pub type ApiResult<T> = Result<T, ApiError>;

/// An HTTP status and a public message rendered as `{"error":"..."}`.
///
/// The client sees the message verbatim. Keep internal diagnostics out of it.
///
/// ```
/// use api_helper::ApiError;
///
/// let error = ApiError::not_found("item not found");
/// assert_eq!(error.status().as_u16(), 404);
/// assert_eq!(error.message(), "item not found");
/// ```
#[derive(Debug, Clone)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    /// Create a new error.
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// `400 Bad Request`.
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    /// `401 Unauthorized`.
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, message)
    }

    /// `404 Not Found`.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    /// `409 Conflict`.
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, message)
    }

    /// `500 Internal Server Error`.
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    /// The status code.
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// The message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::json!({ "error": self.message });
        (self.status, Json(body)).into_response()
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.status, self.message)
    }
}

impl std::error::Error for ApiError {}

/// Wrap a serializable value in a JSON response with status `200 OK`.
///
/// ```
/// use api_helper::{json, ok};
///
/// let response = ok(json!({ "count": 3 }));
/// assert_eq!(response.0["count"], 3);
/// ```
pub fn ok<T: Serialize>(value: T) -> Json<T> {
    Json(value)
}

/// Return a `201 Created` JSON response.
///
/// ```
/// use api_helper::{created, json};
///
/// let response = created(json!({ "id": 42 }));
/// assert_eq!(response.status().as_u16(), 201);
/// ```
pub fn created<T: Serialize>(value: T) -> Response {
    (StatusCode::CREATED, Json(value)).into_response()
}

/// An in-memory map of JSON values shared by all clones of this state.
///
/// ```
/// use api_helper::{AppState, json};
///
/// let state = AppState::new();
/// let reader = state.clone();
/// state.set("name", json!("MySite"));
/// assert_eq!(reader.get("name"), Some(json!("MySite")));
/// assert_eq!(reader.get("missing"), None);
/// ```
#[derive(Debug, Clone, Default)]
pub struct AppState {
    inner: Arc<std::sync::RwLock<serde_json::Map<String, serde_json::Value>>>,
}

impl AppState {
    /// Create empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a value or replace the previous value for this key.
    pub fn set(&self, key: &str, value: serde_json::Value) {
        if let Ok(mut map) = self.inner.write() {
            map.insert(key.to_string(), value);
        }
    }

    /// Return a copy of the value, or `None` if the key is absent or the lock is poisoned.
    pub fn get(&self, key: &str) -> Option<serde_json::Value> {
        self.inner.read().ok()?.get(key).cloned()
    }
}

/// Build an Axum router with `GET /health` and a JSON 404 fallback.
///
/// ```
/// use api_helper::{api_router, ok};
/// use axum::routing::get;
///
/// let app = api_router().route("/hello", get(ok("Hello!")));
/// ```
pub fn api_router() -> axum::Router {
    default_routes()
}

fn default_routes<S: Clone + Send + Sync + 'static>() -> axum::Router<S> {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .fallback(|| async { ApiError::not_found("route not found") })
}

/// Send a GET request and deserialize the JSON response into `T`.
///
/// ```no_run
/// use api_helper::{Value, fetch_json};
///
/// # async fn read() -> Result<(), String> {
/// let status: Value = fetch_json("http://127.0.0.1:3000/status").await?;
/// assert_eq!(status["status"], "ok");
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns a string for unsupported URL schemes, request failures, non-2xx
/// status codes or JSON decoding errors. Only HTTP and HTTPS are supported.
pub async fn fetch_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("unsupported URL scheme".to_string());
    }
    let client = reqwest::Client::new();
    let response = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status().as_u16()));
    }
    response.json::<T>().await.map_err(|e| e.to_string())
}
