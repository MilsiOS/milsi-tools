use reqwest_helper::{ClientExt, HttpError};

#[tokio::main]
async fn main() -> Result<(), HttpError> {
    let client = reqwest::Client::new();
    let text = client.get_text("https://example.com").await?;
    println!("bytes={}", text.len());
    Ok(())
}
