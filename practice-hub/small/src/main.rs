use color_helper::{bold, cyan, green, red, yellow};
use input_helper::{input, input_int_loop, input_required};
use milsi_config::Config;

fn main() {
    let config = Config::new();
    let app_name = config
        .get_str("app")
        .unwrap_or_else(|| "Practice Small".to_string());

    println!("{}", bold(&app_name));

    let name = input_required("Your name: ");
    let age = input_int_loop("Your age: ");
    let city = input("City (optional): ");

    if city.is_empty() {
        println!("{}", yellow("No city provided."));
    } else {
        println!("{}", cyan(&format!("City: {}", city)));
    }

    if age >= 18 {
        println!("{}", green(&format!("Hello, {}! You are an adult.", name)));
    } else {
        println!("{}", red(&format!("Hello, {}! You are still young.", name)));
    }
}
