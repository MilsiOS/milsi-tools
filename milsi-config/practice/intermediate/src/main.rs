use milsi_config::Config;
use std::fs;

fn main() {
    fs::write("app.toml", "host = \"localhost\"\nport = 8080\n").unwrap();
    let cfg = Config::load("app.toml").unwrap();
    println!("{}:{}", cfg.get_str("host").unwrap(), cfg.get_i64("port").unwrap());
    fs::remove_file("app.toml").ok();
}
