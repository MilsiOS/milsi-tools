use reqwest_helper::HttpError;

#[test]
fn error_message() {
    let e = HttpError::new("boom");
    assert_eq!(e.message(), "boom");
    assert_eq!(e.status_code(), None);
}

#[test]
fn error_status() {
    let e = HttpError::status(404);
    assert_eq!(e.status_code(), Some(404));
    assert!(e.to_string().contains("404"));
}
