use milsi_config::ConfigBuilder;

fn main() {
    let cfg = ConfigBuilder::new()
        .default("host", "localhost")
        .default("port", 8080)
        .set("port", 9090)
        .build();
    println!("{}:{}", cfg.get_str("host").unwrap(), cfg.get_i64("port").unwrap());
}
