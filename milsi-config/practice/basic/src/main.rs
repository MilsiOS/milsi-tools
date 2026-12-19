use milsi_config::{Config, Value};

fn main() {
    let mut cfg = Config::new();
    cfg.set("name", Value::Str("demo".into()));
    println!("{}", cfg.get_str("name").unwrap());
}
