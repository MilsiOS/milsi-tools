use milsi_config::{Config, DuplicatePolicy};
use std::fs;

#[test]
fn overwrite_last_wins() {
    let path = "dup_overwrite.env";
    fs::write(path, "THEME=blue\nTHEME=red\n").unwrap();
    let cfg = Config::load_with_policy(path, DuplicatePolicy::Overwrite).unwrap();
    assert_eq!(cfg.get_str("THEME"), Some("red".to_string()));
    fs::remove_file(path).ok();
}

#[test]
fn ignore_keeps_first() {
    let path = "dup_ignore.env";
    fs::write(path, "THEME=blue\nTHEME=red\n").unwrap();
    let cfg = Config::load_with_policy(path, DuplicatePolicy::Ignore).unwrap();
    assert_eq!(cfg.get_str("THEME"), Some("blue".to_string()));
    fs::remove_file(path).ok();
}

#[test]
fn reject_reports_conflict() {
    let path = "dup_reject.env";
    fs::write(path, "THEME=blue\nTHEME=red\n").unwrap();
    let err = Config::load_with_policy(path, DuplicatePolicy::Reject).unwrap_err();
    assert!(err.contains("duplicate"));
    assert!(err.contains("THEME"));
    assert!(err.contains("blue -> red"));
    fs::remove_file(path).ok();
}

#[test]
fn reject_reports_ini_section_conflict() {
    let path = "dup_reject.ini";
    fs::write(path, "[theme]\nmain=blue\nmain=red\n").unwrap();
    let err = Config::load_with_policy(path, DuplicatePolicy::Reject).unwrap_err();
    assert!(err.contains("theme.main"));
    fs::remove_file(path).ok();
}

#[test]
fn no_duplicates_is_fine() {
    let path = "dup_clean.env";
    fs::write(path, "A=1\nB=2\n").unwrap();
    let cfg = Config::load_with_policy(path, DuplicatePolicy::Reject).unwrap();
    assert_eq!(cfg.get_str("A"), Some("1".to_string()));
    fs::remove_file(path).ok();
}
