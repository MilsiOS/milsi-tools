use super::*;
use reqwest::{Client, StatusCode};
use std::time::Duration;
use tokio::net::TcpListener;

#[tokio::test]
async fn milsi_endpoints() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        axum::serve(listener, app().into_router()).await.unwrap();
    });
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()?;

    for (path, status, expected) in [
        (
            "/hello",
            StatusCode::OK,
            json!({"message": "Привет! Это быстрый API на MilsiOS.", "lang": "ru"}),
        ),
        (
            "/status",
            StatusCode::OK,
            json!({"status": "ok", "application": "MyRuSite"}),
        ),
        (
            "/missing",
            StatusCode::NOT_FOUND,
            json!({"error": "route not found"}),
        ),
    ] {
        let response = client.get(format!("{base}{path}")).send().await?;
        assert_eq!(response.status(), status, "{path}");
        assert_eq!(response.headers()["content-type"], "application/json");
        assert_eq!(response.json::<Value>().await?, expected, "{path}");
    }

    let health = client.get(format!("{base}/health")).send().await?;
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(health.text().await?, "ok");
    server.abort();
    Ok(())
}
