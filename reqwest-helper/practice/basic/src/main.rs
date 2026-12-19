use reqwest_helper::fetch_text;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    match fetch_text(&client, "https://example.com").await {
        Ok(t) => println!("len={}", t.len()),
        Err(e) => println!("error: {}", e),
    }
}
