use config_helper::*;

fn main() {
    let cfg = ConfigBuilder::new()
        .default("port", 8080)
        .default("host", "127.0.0.1")
        .default("debug", false)
        .env_override("APP_PORT", "port")
        .env_override("APP_HOST", "host")
        .build();

    println!("host = {}", cfg.get_str("host").unwrap());
    println!("port = {}", cfg.get_i64("port").unwrap());
    println!("debug = {}", cfg.get_bool("debug").unwrap());
}
