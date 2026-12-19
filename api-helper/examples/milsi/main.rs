use api_helper::{Api, AppState, Json, State, Value, json, ok};

#[cfg(test)]
mod tests;

async fn status(State(state): State<AppState>) -> Json<Value> {
    let name = state.get("app_name").unwrap_or_else(|| json!("MilsiApp"));
    ok(json!({ "status": "ok", "application": name }))
}

fn app() -> Api {
    let greeting = json!({
        "message": "Привет! Это быстрый API на MilsiOS.",
        "lang": "ru"
    });

    Api::new()
        .set("app_name", "MyRuSite")
        .get("/hello", ok(greeting))
        .get("/status", status)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = 3000;
    println!("Запуск сервера на http://localhost:{port}/hello");
    app().serve(("0.0.0.0", port)).await
}
