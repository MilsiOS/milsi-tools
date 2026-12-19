use milsi_config::{Config, Value};
use std::fs;

fn load(path: &str) -> Config {
    Config::load(path).unwrap_or_else(|_| Config::new())
}

fn main() {
    fs::write("app.env", "HOST=localhost\nPORT=8080\n").unwrap();
    let mut cfg = load("app.env");
    cfg.apply_defaults(&[
        ("HOST", Value::Str("0.0.0.0".into())),
        ("PORT", Value::Int(3000)),
        ("DEBUG", Value::Bool(false)),
    ]);
    for key in cfg.keys() {
        println!("{} = {:?}", key, cfg.get(&key));
    }
    fs::remove_file("app.env").ok();
}
