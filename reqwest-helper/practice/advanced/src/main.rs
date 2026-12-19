use reqwest_helper::{fetch_text, HttpError};

async fn try_url(client: &reqwest::Client, url: &str) {
    match fetch_text(client, url).await {
        Ok(t) => println!("{} -> {} bytes", url, t.len()),
        Err(e) => println!("{} -> {} (status {:?})", url, e, e.status_code()),
    }
}

#[tokio::main]
async fn main() -> Result<(), HttpError> {
    let client = reqwest::Client::new();
    try_url(&client, "https://example.com").await;
    try_url(&client, "https://httpbin.org/status/404").await;
    Ok(())
}
