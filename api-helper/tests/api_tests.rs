use api_helper::{Api, ApiError, AppState, Json, State, Value, created, json, ok};
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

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

#[tokio::test]
async fn get_and_post_share_state_on_the_same_path() {
    let app = Api::new()
        .set("name", "first")
        .get("/name", |State(state): State<AppState>| async move {
            ok(state.get("name"))
        })
        .post(
            "/name",
            |State(state): State<AppState>, Json(name): Json<String>| async move {
                state.set("name", json!(name));
                created(name)
            },
        )
        .into_router();

    for (method, body, status, expected) in [
        ("GET", "", StatusCode::OK, "first"),
        ("POST", r#""second""#, StatusCode::CREATED, "second"),
        ("GET", "", StatusCode::OK, "second"),
    ] {
        let request = Request::builder()
            .method(method)
            .uri("/name")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), status);
        let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), expected);
    }
}

#[tokio::test]
async fn serve_reports_an_occupied_port() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let error = Api::new()
        .serve(listener.local_addr().unwrap())
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
}
