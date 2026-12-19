use config_helper::*;

fn main() {
    let mut cfg = Config::new();
    cfg.set("host", Value::Str("127.0.0.1".to_string()));
    cfg.set("port", Value::Int(8080));
    cfg.apply_defaults(&[
        ("host", Value::Str("0.0.0.0".to_string())),
        ("port", Value::Int(3000)),
        ("debug", Value::Bool(false)),
    ]);

    println!("host = {}", cfg.get_str("host").unwrap());
    println!("port = {}", cfg.get_i64("port").unwrap());
    println!("debug = {}", cfg.get_bool("debug").unwrap());
}
