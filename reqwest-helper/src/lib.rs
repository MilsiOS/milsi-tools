//! Small helpers for HTTP client code with [`reqwest`].
//!
//! # Quick start
//!
//! ```no_run
//! use reqwest_helper::{fetch_json, ClientExt};
//! use serde::Deserialize;
//!
//! #[derive(Deserialize)]
//! struct User { name: String }
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = reqwest::Client::new();
//! let user: User = fetch_json(&client, "https://example.com/user").await?;
//! println!("{}", user.name);
//!
//! let text = client.get_text("https://example.com").await?;
//! # Ok(())
//! # }
//! ```
//!
//! The crate provides:
//!
//! - [`HttpError`] — a simple error type for HTTP failures.
//! - [`HttpResult`] — `Result<T, HttpError>`.
//! - [`ClientExt`] — extension methods on `reqwest::Client`.
//! - [`fetch_json`] / [`fetch_text`] — one-shot helpers.

pub mod security;

pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};

use serde::de::DeserializeOwned;

/// An HTTP error.
#[derive(Debug)]
pub struct HttpError {
    message: String,
    status: Option<u16>,
}

impl HttpError {
    /// Create an error from a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            status: None,
        }
    }

    /// Create an error from a status code.
    pub fn status(status: u16) -> Self {
        Self {
            message: format!("HTTP {}", status),
            status: Some(status),
        }
    }

    /// The error message.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The status code, if any.
    pub fn status_code(&self) -> Option<u16> {
        self.status
    }
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.status {
            Some(code) => write!(f, "HTTP {}: {}", code, self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for HttpError {}

/// Convenient result type for HTTP helpers.
pub type HttpResult<T> = Result<T, HttpError>;

/// Extension methods for `reqwest::Client`.
pub trait ClientExt {
    /// GET a URL and return the response body as text.
    fn get_text(&self, url: &str) -> impl std::future::Future<Output = HttpResult<String>> + Send;

    /// GET a URL and deserialize the body as JSON.
    fn get_json<T: DeserializeOwned>(
        &self,
        url: &str,
    ) -> impl std::future::Future<Output = HttpResult<T>> + Send;
}

fn check_url(url: &str) -> HttpResult<()> {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        Ok(())
    } else {
        Err(HttpError::new("unsupported URL scheme"))
    }
}

impl ClientExt for reqwest::Client {
    async fn get_text(&self, url: &str) -> HttpResult<String> {
        check_url(url)?;
        let response = self
            .get(url)
            .send()
            .await
            .map_err(|e| HttpError::new(e.to_string()))?;
        let status = response.status().as_u16();
        if !response.status().is_success() {
            return Err(HttpError::status(status));
        }
        response
            .text()
            .await
            .map_err(|e| HttpError::new(e.to_string()))
    }

    async fn get_json<T: DeserializeOwned>(&self, url: &str) -> HttpResult<T> {
        check_url(url)?;
        let response = self
            .get(url)
            .send()
            .await
            .map_err(|e| HttpError::new(e.to_string()))?;
        let status = response.status().as_u16();
        if !response.status().is_success() {
            return Err(HttpError::status(status));
        }
        response
            .json::<T>()
            .await
            .map_err(|e| HttpError::new(e.to_string()))
    }
}

/// GET a URL and return the body as text.
pub async fn fetch_text(client: &reqwest::Client, url: &str) -> HttpResult<String> {
    client.get_text(url).await
}

/// GET a URL and deserialize the body as JSON.
pub async fn fetch_json<T: DeserializeOwned>(client: &reqwest::Client, url: &str) -> HttpResult<T> {
    client.get_json(url).await
}

/// POST JSON and deserialize the response as JSON.
pub async fn post_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    body: &serde_json::Value,
) -> HttpResult<T> {
    check_url(url)?;
    let response = client
        .post(url)
        .json(body)
        .send()
        .await
        .map_err(|e| HttpError::new(e.to_string()))?;
    let status = response.status().as_u16();
    if !response.status().is_success() {
        return Err(HttpError::status(status));
    }
    response
        .json::<T>()
        .await
        .map_err(|e| HttpError::new(e.to_string()))
}
