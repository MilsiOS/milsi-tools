# api-helper

Fast and simple building blocks for APIs in Rust.

## Install

```toml
[dependencies]
api-helper = "0.1.0"
```

## Quick start

```rust
use axum::{routing::get, Router};
use api_helper::{api_router, ok, ApiError, ApiResult};

async fn hello() -> ApiResult<String> {
    ok("Hello".to_string())
}

async fn fail() -> ApiResult<String> {
    Err(ApiError::bad_request("invalid input"))
}

let app = Router::new()
    .route("/hello", get(hello))
    .route("/fail", get(fail))
    .merge(api_router());
```

## What it does

- `ApiError` / `ApiResult<T>` — JSON errors with status codes.
- `ok` / `created` — ready JSON responses.
- `AppState` — shared state for `axum`'s `State`.
- `api_router` — health endpoint plus not-found fallback.
- `fetch_json` — quick call to another API.

## Docs

https://docs.rs/api-helper

## Authors

Milsidie & Sinvides
