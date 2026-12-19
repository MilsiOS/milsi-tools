use reqwest_helper::{ClientExt, HttpError};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Ip { ip: String }

#[tokio::main]
async fn main() -> Result<(), HttpError> {
    let client = reqwest::Client::new();
    let ip: Ip = client.get_json("https://api.ipify.org?format=json").await?;
    println!("ip={}", ip.ip);
    Ok(())
}
