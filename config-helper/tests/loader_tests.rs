use milsi_config::*;
use std::fs;

#[test]
fn load_env_file() {
    let path = "test.env";
    fs::write(path, "HOST=localhost\nPORT=8080\nDEBUG=true\n").unwrap();
    let cfg = Config::load(path).unwrap();
    assert_eq!(cfg.get_str("HOST"), Some("localhost".to_string()));
    assert_eq!(cfg.get_i64("PORT"), Some(8080));
    assert_eq!(cfg.get_bool("DEBUG"), Some(true));
    fs::remove_file(path).ok();
}

#[test]
fn load_ini_file() {
    let path = "test.ini";
    fs::write(path, "[db]\nhost=localhost\nport=5432\n").unwrap();
    let cfg = Config::load(path).unwrap();
    assert_eq!(cfg.get_str("db.host"), Some("localhost".to_string()));
    assert_eq!(cfg.get_i64("db.port"), Some(5432));
    fs::remove_file(path).ok();
}

#[test]
fn load_toml_file() {
    fs::write(
        "test.toml",
        "host = \"localhost\"\nport = 8080\n[db]\nuser = \"root\"\n",
    )
    .unwrap();
    let cfg = Config::load("test.toml").unwrap();
    assert_eq!(cfg.get_str("host"), Some("localhost".to_string()));
    assert_eq!(cfg.get_i64("port"), Some(8080));
    assert_eq!(cfg.get_str("db.user"), Some("root".to_string()));
    fs::remove_file("test.toml").ok();
}

#[test]
fn load_yaml_file() {
    let path = "test.yaml";
    fs::write(path, "host: localhost\nport: 8080\ndebug: true\n").unwrap();
    let cfg = Config::load(path).unwrap();
    assert_eq!(cfg.get_str("host"), Some("localhost".to_string()));
    assert_eq!(cfg.get_i64("port"), Some(8080));
    assert_eq!(cfg.get_bool("debug"), Some(true));
    fs::remove_file(path).ok();
}

#[test]
fn unsupported_format() {
    let path = "test.txt";
    fs::write(path, "x").unwrap();
    let err = Config::load(path).unwrap_err();
    assert!(err.contains("unsupported"));
    fs::remove_file(path).ok();
}

#[test]
fn missing_file() {
    assert!(Config::load("no-such-file.toml").is_err());
}
