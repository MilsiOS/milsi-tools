use input_helper::*;

fn main() {
    let age = input_int("Your age: ").unwrap_or(0);
    let height = input_f64("Your height: ").unwrap_or(0.0);
    println!("{} / {:.2}", age, height);
}
