# config-helper

Easy config loading from TOML, ENV, INI and YAML with defaults.

## Install

```toml
[dependencies]
config-helper = "0.1.0"
```

## Quick start

```rust
use config_helper::*;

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

## Builder with defaults and ENV overrides

```rust
let cfg = ConfigBuilder::new()
    .default("port", 8080)
    .default("host", "127.0.0.1")
    .env_override("APP_PORT", "port")
    .build();
```

## Authors

Milsidie & Sinvides
