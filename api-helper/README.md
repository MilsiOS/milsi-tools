# api-helper

Fast and simple building blocks for APIs in Rust.

## Run the MilsiOS example

From the repository root, run the following command with Rust 1.88 or later.

```sh
cargo run --locked --manifest-path api-helper/Cargo.toml --example milsi
```

Open [the greeting](http://localhost:3000/hello) or [the status page](http://localhost:3000/status).
The [example](examples/milsi/main.rs) listens on all IPv4 interfaces.
Use `127.0.0.1:3000` for local access only.

[See the endpoint reference and add your first route](examples/milsi/README.md).

## Quick start

The `Api` builder is available in this checkout. For an app in a sibling
directory of `api-helper`, use the local crate in your `Cargo.toml`.

```toml
[dependencies]
api-helper = { path = "../api-helper" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Save this as `src/main.rs` and run `cargo run`.

```rust
use api_helper::{Api, Json, Value, created, json, ok};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    Api::new()
        .get("/hello", ok(json!({ "message": "Hello!" })))
        .post("/items", |Json(item): Json<Value>| async move {
            created(item)
        })
        .serve("127.0.0.1:3000")
        .await
}
```

Try the routes in a second terminal with curl 7.82 or later.

```sh
curl -i http://127.0.0.1:3000/hello
curl -i --json '{"name":"pencil"}' http://127.0.0.1:3000/items
```

The GET request returns `200 OK` with `{"message":"Hello!"}`.
The POST request returns `201 Created` with `{"name":"pencil"}` without storing the item.
Use `.set("name", "MilsiApp")` and `State<AppState>` to share values across requests.
Call `.into_router()` to add Axum middleware or other HTTP methods.

For the previously published helpers, use `api-helper = "0.1.4"`.

## What it does

- `ApiError` / `ApiResult<T>` — JSON errors with status codes.
- `ok` / `created` — ready JSON responses.
- `AppState` — shared state for `axum`'s `State`.
- `Api::new()` and `api_router()` both include `GET /health` and a JSON 404 fallback.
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

## API reference

Run `cargo doc --no-deps --open` from the `api-helper` directory to browse the
API in this checkout, including the `Api` builder and its examples.
For released versions, see [api-helper on docs.rs](https://docs.rs/api-helper).

## Authors

Milsidie & Sinvides
