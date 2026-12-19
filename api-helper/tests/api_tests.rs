use api_helper::{ApiError, AppState, created, ok};

#[test]
fn ok_wraps_value() {
    let response = ok("hi".to_string());
    assert_eq!(response.0, "hi");
}

#[test]
fn created_builds_response() {
    let _ = created(serde_json::json!({ "id": 1 }));
}

#[test]
fn error_constructors() {
    let e = ApiError::bad_request("bad");
    assert_eq!(e.status(), axum::http::StatusCode::BAD_REQUEST);
    assert_eq!(e.message(), "bad");

    let e = ApiError::conflict("dup");
    assert_eq!(e.status(), axum::http::StatusCode::CONFLICT);
}

#[test]
fn app_state_set_get() {
    let state = AppState::new();
    state.set("key", serde_json::json!(42));
    assert_eq!(state.get("key"), Some(serde_json::json!(42)));
    assert_eq!(state.get("missing"), None);
}
