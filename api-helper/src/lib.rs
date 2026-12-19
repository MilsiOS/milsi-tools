//! Fast and simple building blocks for APIs in Rust.
//!
//! Everything you need to write a small JSON API in a few lines:
//!
//! - [`Api`] — register routes, share state and start the server.
//! - [`ApiError`] / [`ApiResult`] — handler errors rendered as JSON.
//! - [`ok`] / [`created`] — JSON responses with status codes.
//! - [`AppState`] — shared state you can drop into `axum`'s `State`.
//! - [`api_router`] — a router with health and not-found handlers.
//! - [`fetch_json`] — a tiny HTTP client helper for calling other APIs.
//!
//! # Quick start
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

/// Convenient result type for API handlers.
pub type ApiResult<T> = Result<T, ApiError>;

/// An API error rendered as JSON.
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

/// Wrap a value in a JSON response.
pub fn ok<T: Serialize>(value: T) -> Json<T> {
    Json(value)
}

/// Return a `201 Created` JSON response.
pub fn created<T: Serialize>(value: T) -> Response {
    (StatusCode::CREATED, Json(value)).into_response()
}

/// Shared application state.
#[derive(Debug, Clone, Default)]
pub struct AppState {
    inner: Arc<std::sync::RwLock<serde_json::Map<String, serde_json::Value>>>,
}

impl AppState {
    /// Create empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a value.
    pub fn set(&self, key: &str, value: serde_json::Value) {
        if let Ok(mut map) = self.inner.write() {
            map.insert(key.to_string(), value);
        }
    }

    /// Get a value.
    pub fn get(&self, key: &str) -> Option<serde_json::Value> {
        self.inner.read().ok()?.get(key).cloned()
    }
}

/// A router with `/health` and a not-found fallback.
pub fn api_router() -> axum::Router {
    default_routes()
}

fn default_routes<S: Clone + Send + Sync + 'static>() -> axum::Router<S> {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .fallback(|| async { ApiError::not_found("route not found") })
}

/// Fetch JSON from another API.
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
