use config_helper::*;

#[test]
fn str_value() {
    let v = Value::Str("hello".to_string());
    assert_eq!(v.as_str(), Some("hello".to_string()));
}

#[test]
fn int_value() {
    let v = Value::Int(42);
    assert_eq!(v.as_i64(), Some(42));
    assert_eq!(v.as_f64(), Some(42.0));
}

#[test]
fn float_value() {
    let v = Value::Float(3.14);
    assert!((v.as_f64().unwrap() - 3.14).abs() < 0.001);
}

#[test]
fn bool_value() {
    let v = Value::Bool(true);
    assert_eq!(v.as_bool(), Some(true));
    assert_eq!(v.as_i64(), Some(1));
}

#[test]
fn str_to_bool() {
    assert_eq!(Value::Str("yes".to_string()).as_bool(), Some(true));
    assert_eq!(Value::Str("OFF".to_string()).as_bool(), Some(false));
    assert_eq!(Value::Str("maybe".to_string()).as_bool(), None);
}

#[test]
fn str_to_int() {
    assert_eq!(Value::Str(" 123 ".to_string()).as_i64(), Some(123));
}

#[test]
fn null_value() {
    let v = Value::Null;
    assert_eq!(v.as_str(), None);
    assert_eq!(v.as_i64(), None);
    assert_eq!(v.as_bool(), None);
}

#[test]
fn from_conversions() {
    assert_eq!(Value::from("x"), Value::Str("x".to_string()));
    assert_eq!(Value::from(5i32), Value::Int(5));
    assert_eq!(Value::from(true), Value::Bool(true));
}
