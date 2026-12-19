use milsi_config::{Config, Value};

fn main() {
    let mut cfg = Config::new();
    cfg.set("port", Value::Int(8080));
    cfg.apply_defaults(&[
        ("port", Value::Int(3000)),
        ("debug", Value::Bool(false)),
    ]);
    println!("port={} debug={}", cfg.get_i64("port").unwrap(), cfg.get_bool("debug").unwrap());
}
