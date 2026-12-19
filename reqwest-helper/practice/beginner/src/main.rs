use reqwest_helper::fetch_json;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    match fetch_json::<serde_json::Value>(&client, "https://api.ipify.org?format=json").await {
        Ok(v) => println!("{}", v),
        Err(e) => println!("error: {}", e),
    }
}
