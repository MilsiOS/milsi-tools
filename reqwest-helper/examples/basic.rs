use reqwest_helper::{fetch_json, HttpError};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct IpInfo {
    ip: String,
}

#[tokio::main]
async fn main() -> Result<(), HttpError> {
    let client = reqwest::Client::new();

    match fetch_json::<IpInfo>(&client, "https://api.ipify.org?format=json").await {
        Ok(info) => println!("your ip: {}", info.ip),
        Err(e) => println!("request failed: {}", e),
    }

    Ok(())
}
