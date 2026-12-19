use config_helper::*;

#[test]
fn set_and_get() {
    let mut cfg = Config::new();
    cfg.set("key", Value::Str("value".to_string()));
    assert_eq!(cfg.get_str("key"), Some("value".to_string()));
}

#[test]
fn defaults_fill_missing() {
    let mut cfg = Config::new();
    cfg.set("host", Value::Str("127.0.0.1".to_string()));
    cfg.apply_defaults(&[
        ("host", Value::Str("0.0.0.0".to_string())),
        ("port", Value::Int(8080)),
    ]);
    assert_eq!(cfg.get_str("host"), Some("127.0.0.1".to_string()));
    assert_eq!(cfg.get_i64("port"), Some(8080));
}

#[test]
fn merge_overrides() {
    let mut a = Config::new();
    a.set("host", Value::Str("a".to_string()));
    let mut b = Config::new();
    b.set("host", Value::Str("b".to_string()));
    b.set("port", Value::Int(8080));
    a.merge(b);
    assert_eq!(a.get_str("host"), Some("b".to_string()));
    assert_eq!(a.get_i64("port"), Some(8080));
}

#[test]
fn builder_defaults_and_set() {
    let cfg = ConfigBuilder::new()
        .default("port", 8080)
        .set("port", 9090)
        .default("debug", false)
        .build();
    assert_eq!(cfg.get_i64("port"), Some(9090));
    assert_eq!(cfg.get_bool("debug"), Some(false));
}

#[test]
fn builder_from_config() {
    let mut c = Config::new();
    c.set("k", Value::Int(1));
    let cfg = ConfigBuilder::from_config(c).default("other", 2).build();
    assert_eq!(cfg.get_i64("k"), Some(1));
    assert_eq!(cfg.get_i64("other"), Some(2));
}

#[test]
fn keys_len_contains() {
    let mut cfg = Config::new();
    cfg.set("a", Value::Int(1));
    assert_eq!(cfg.len(), 1);
    assert!(cfg.contains("a"));
    assert!(cfg.keys().contains(&"a".to_string()));
}
