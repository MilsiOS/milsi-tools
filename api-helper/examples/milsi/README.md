# MilsiOS API example

Run the following command from the repository root with Rust 1.88 or later.

```sh
cargo run --locked --manifest-path api-helper/Cargo.toml --example milsi
```

Open [the greeting](http://localhost:3000/hello) in a browser. Press Ctrl+C in
the terminal to stop the server.

## Endpoint reference

All four requests use GET and take no parameters. The server returns JSON
except for the plain-text health check.

| Path | HTTP status | Response body |
| --- | --- | --- |
| [`/hello`](http://localhost:3000/hello) | 200 OK | `{"message":"Hello from MilsiOS!","lang":"en"}` |
| [`/status`](http://localhost:3000/status) | 200 OK | `{"status":"ok","application":"MySite"}` |
| [`/health`](http://localhost:3000/health) | 200 OK | `ok` |
| [`/missing`](http://localhost:3000/missing) or any unknown path | 404 Not Found | `{"error":"route not found"}` |

To check the status code and headers as well as the body, run these commands
in a second terminal.

```sh
curl -i http://localhost:3000/status
curl -i http://localhost:3000/missing
```

## Change the application name

In [main.rs](main.rs), replace `MySite` in `.set("app_name", "MySite")` and
restart the server. The `status` handler reads the name from shared state on
each request. If you remove the setting, the handler uses `MilsiApp`.

## Add a route

In `app()`, add this line after `.get("/status", status)`.

```rust
.get("/version", ok(json!({ "version": "1.0" })))
```

Restart the server and open [the version endpoint](http://localhost:3000/version).
For routes that read request data, pass an async handler. The
[POST example](../../README.md#quick-start) shows how to accept a JSON body.

## Change the address or port

The server listens on all IPv4 interfaces on port 3000. For local access only,
replace `0.0.0.0` with `127.0.0.1` in `.serve(...)`. If port 3000 is busy,
change `port` to 3001 and use the URL printed at startup.
