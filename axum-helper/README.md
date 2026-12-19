# axum-helper

Small helpers for building axum web services.

## Install

```toml
[dependencies]
axum-helper = "0.1.1"
```

## Quick start

```rust
use axum::{routing::get, Router};
use axum_helper::{health_router, AppError, AppResult};

async fn hello() -> AppResult<String> {
    Ok("Hello".to_string())
}

async fn fail() -> AppResult<String> {
    Err(AppError::bad_request("bad request"))
}

let app = Router::new()
    .route("/", get(hello))
    .route("/fail", get(fail))
    .merge(health_router());
```

## What it does

- `AppResult<T>` — `Result<T, AppError>` for handlers.
- `AppError` — errors with `bad_request`, `unauthorized`, `not_found`, `internal`.
- `json_error` / `json_with_status` — JSON responses.
- `not_found` — fallback handler.
- `health_router` — a router with `/health`.

## Security helpers

```rust
use axum_helper::*;

let hash = sha256_hex(b"secret");
assert!(sha256_verify(b"secret", &hash));
assert!(secure_eq("token", "token"));
```

`sha1_hex`, `sha256_hex`, `sha1_verify`, `sha256_verify` and `secure_eq` use
constant-time comparison. SHA-1 is for compatibility only.

## Docs

https://docs.rs/axum-helper

## Authors

Milsidie & Sinvides
