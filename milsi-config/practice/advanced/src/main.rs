use milsi_config::{Config, ConfigBuilder};
use std::fs;

fn main() {
    fs::write("app.ini", "[db]\nhost=localhost\nport=5432\n").unwrap();
    let base = Config::load("app.ini").unwrap();
    let cfg = ConfigBuilder::from_config(base)
        .default("db.port", 5432)
        .env_override("APP_DB_HOST", "db.host")
        .build();
    println!("host={} port={}",
        cfg.get_str("db.host").unwrap_or_default(),
        cfg.get_i64("db.port").unwrap_or(0));
    fs::remove_file("app.ini").ok();
}
