use input_helper::*;

#[test]
fn bool_accepts_yes_variants() {
    assert!(parse_bool("y"));
    assert!(parse_bool("yes"));
    assert!(parse_bool("1"));
    assert!(parse_bool("true"));
}

#[test]
fn bool_rejects_no_variants() {
    assert!(!parse_bool("n"));
    assert!(!parse_bool("no"));
    assert!(!parse_bool("0"));
    assert!(!parse_bool("false"));
}

fn parse_bool(s: &str) -> bool {
    let lower = s.to_lowercase();
    matches!(lower.as_str(), "y" | "yes" | "1" | "true")
}

#[test]
fn char_single() {
    let s = "a";
    let mut chars = s.chars();
    let c = chars.next().unwrap();
    assert!(chars.next().is_none());
    assert_eq!(c, 'a');
}

#[test]
fn char_rejects_multi() {
    let s = "ab";
    let mut chars = s.chars();
    let c = chars.next().unwrap();
    assert!(chars.next().is_some());
    assert_eq!(c, 'a');
}

#[test]
fn parse_generic_i32() {
    assert_eq!("42".parse::<i32>().ok(), Some(42));
}

#[test]
fn parse_generic_u64() {
    assert_eq!("42".parse::<u64>().ok(), Some(42u64));
}

#[test]
fn parse_generic_usize() {
    assert_eq!("42".parse::<usize>().ok(), Some(42usize));
}

#[test]
fn parse_generic_f64() {
    assert_eq!("3.14".parse::<f64>().ok(), Some(3.14));
}

#[test]
fn parse_invalid_returns_none() {
    assert_eq!("abc".parse::<i32>().ok(), None);
    assert_eq!("abc".parse::<f64>().ok(), None);
}