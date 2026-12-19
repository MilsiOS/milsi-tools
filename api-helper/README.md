# api-helper

Fast and simple building blocks for APIs in Rust.

## Install

```toml
[dependencies]
api-helper = "0.1.4"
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

## Security helpers

```rust
use api_helper::*;

let hash = sha256_hex(b"secret");
assert!(sha256_verify(b"secret", &hash));
```

`fetch_json` rejects URLs that are not `http://` or `https://`.
`sha1_hex`, `sha256_hex`, `sha1_verify`, `sha256_verify` and `secure_eq` use
constant-time comparison. SHA-1 is for compatibility only.

## Docs

https://docs.rs/api-helper

## Authors

Milsidie & Sinvides
