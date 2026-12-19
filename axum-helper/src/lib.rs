//! Small helpers for building [`axum`] web services.
//!
//! # Quick start
//!
//! ```no_run
//! use axum::{routing::get, Router};
//! use axum_helper::{json_error, AppResult};
//!
//! async fn handler() -> AppResult<String> {
//!     Ok("hello".to_string())
//! }
//!
//! let app: Router<()> = Router::new().route("/", get(handler));
//! ```
//!
//! The crate gives you:
//!
//! - [`AppResult`] — an alias for `Result<T, AppError>`.
//! - [`AppError`] — an error type that turns into a JSON response.
//! - [`json_error`] — a ready-to-use JSON error response.
//! - [`health_router`] — a router with a `/health` endpoint.
//! - [`not_found`] — a fallback handler for unmatched routes.

pub mod security;

pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Convenient result type for handlers.
pub type AppResult<T> = Result<T, AppError>;

/// An error that is rendered as JSON.
#[derive(Debug, Clone)]
pub struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    /// Create an error with a status code and message.
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// A `400 Bad Request` error.
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    /// A `401 Unauthorized` error.
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, message)
    }

    /// A `404 Not Found` error.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    /// A `500 Internal Server Error`.
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    /// The status code of this error.
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// The message of this error.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        json_error(self.status, &self.message)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.status, self.message)
    }
}

impl std::error::Error for AppError {}

/// Build a JSON error response.
pub fn json_error(status: StatusCode, message: &str) -> Response {
    let body = serde_json::json!({ "error": message });
    (status, Json(body)).into_response()
}

/// A JSON success response with a custom status code.
pub fn json_with_status<T: Serialize>(status: StatusCode, value: T) -> Response {
    (status, Json(value)).into_response()
}

/// A fallback handler for unmatched routes.
pub async fn not_found() -> AppError {
    AppError::not_found("route not found")
}

/// A router with a health check endpoint at `/health`.
///
/// ```no_run
/// use axum::Router;
/// use axum_helper::health_router;
///
/// let app = Router::new().merge(health_router());
/// ```
pub fn health_router() -> axum::Router {
    axum::Router::new().route("/health", axum::routing::get(|| async { "ok" }))
}
