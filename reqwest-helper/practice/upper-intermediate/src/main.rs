use reqwest_helper::{post_json, HttpError};
use serde_json::json;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    match post_json::<serde_json::Value>(
        &client,
        "https://httpbin.org/post",
        &json!({"hello": "world"}),
    ).await {
        Ok(v) => println!("{}", v),
        Err(e) => println!("failed: {}", e),
    }
}
