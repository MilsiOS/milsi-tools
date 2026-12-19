# reqwest-helper

Small helpers for HTTP client code with reqwest.

## Install

```toml
[dependencies]
reqwest-helper = "0.1.0"
```

## Quick start

```rust
use reqwest_helper::{fetch_json, ClientExt};
use serde::Deserialize;

#[derive(Deserialize)]
struct User { name: String }

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = reqwest::Client::new();
let user: User = fetch_json(&client, "https://example.com/user").await?;
let text = client.get_text("https://example.com").await?;
# Ok(())
# }
```

## What it does

- `HttpError` / `HttpResult<T>` — simple HTTP errors.
- `ClientExt` — `get_text` and `get_json` on `reqwest::Client`.
- `fetch_text` / `fetch_json` — one-shot GET helpers.
- `post_json` — POST JSON and parse the response.

## Docs

https://docs.rs/reqwest-helper

## Authors

Milsidie & Sinvides
