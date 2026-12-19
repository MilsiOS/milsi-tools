use reqwest_helper::{fetch_json, HttpError};
use serde_json::Value;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .expect("client");
    let urls = [
        "https://api.ipify.org?format=json",
        "https://httpbin.org/get",
        "https://httpbin.org/status/500",
    ];
    let mut ok = 0;
    for url in urls {
        match fetch_json::<Value>(&client, url).await {
            Ok(_) => { ok += 1; println!("{} ok", url); }
            Err(e) => println!("{} failed: {}", url, e),
        }
    }
    println!("{}/{} succeeded", ok, urls.len());
}
