use axum::http::StatusCode;
use axum_helper::{AppError, json_error, not_found};

#[test]
fn error_constructors() {
    let e = AppError::bad_request("bad");
    assert_eq!(e.status(), StatusCode::BAD_REQUEST);
    assert_eq!(e.message(), "bad");

    let e = AppError::unauthorized("no");
    assert_eq!(e.status(), StatusCode::UNAUTHORIZED);

    let e = AppError::internal("oops");
    assert_eq!(e.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn not_found_handler() {
    let err = not_found().await;
    assert_eq!(err.status(), StatusCode::NOT_FOUND);
}

#[test]
fn json_error_builds() {
    let _ = json_error(StatusCode::BAD_REQUEST, "bad");
}
