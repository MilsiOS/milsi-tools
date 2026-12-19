use milsi_config::Config;
use std::fs;

fn main() {
    fs::write("app.yaml", "host: localhost\nport: 8080\ndebug: true\n").unwrap();
    let cfg = Config::load("app.yaml").unwrap();
    println!("host={} port={} debug={}",
        cfg.get_str("host").unwrap_or_default(),
        cfg.get_i64("port").unwrap_or(0),
        cfg.get_bool("debug").unwrap_or(false));
    fs::remove_file("app.yaml").ok();
}
