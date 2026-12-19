# milsi-config

Easy config loading from TOML, ENV, INI and YAML with defaults.

## Install

```toml
[dependencies]
milsi-config = "0.1.2"
```

## Quick start

```rust
use milsi_config::*;

fn main() {
    let mut cfg = Config::new();
    cfg.set("host", Value::Str("127.0.0.1".to_string()));
    cfg.set("port", Value::Int(8080));
    cfg.apply_defaults(&[
        ("port", Value::Int(3000)),
        ("debug", Value::Bool(false)),
    ]);
    println!("host = {}", cfg.get_str("host").unwrap());
    println!("port = {}", cfg.get_i64("port").unwrap());
}
```

## Supported formats

- TOML (`.toml`)
- YAML (`.yaml`, `.yml`)
- INI (`.ini`)
- ENV (`.env`)

## Loading a file

```rust
let cfg = Config::load("config.toml").unwrap();
```

## Duplicate keys

By default the last value wins. You can choose a different policy when loading:

```rust
use milsi_config::{Config, DuplicatePolicy};

let cfg = Config::load_with_policy("config.env", DuplicatePolicy::Ignore)?;
// or DuplicatePolicy::Reject — returns an error listing every conflict
```

Policies: `Overwrite` (last wins), `Ignore` (first wins), `Reject` (fail with a list of conflicting keys). Useful when the same config is deployed to several servers — `Reject` tells you exactly where values disagree.

## Builder with defaults and ENV overrides

```rust
let cfg = ConfigBuilder::new()
    .default("port", 8080)
    .default("host", "127.0.0.1")
    .env_override("APP_PORT", "port")
    .build();
```

## Security helpers

```rust
use milsi_config::*;

let hash = sha256_hex(b"secret");
assert!(sha256_verify(b"secret", &hash));
```

`sha1_hex`, `sha256_hex`, `sha1_verify`, `sha256_verify` and `secure_eq` use
constant-time comparison. SHA-1 is for compatibility only.

## Authors

Milsidie & Sinvides
