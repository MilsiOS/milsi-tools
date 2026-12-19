use input_helper::*;

fn main() {
    match input_opt("Enter a line (EOF-safe): ") {
        Some(s) => println!("Got: {}", s),
        None => println!("Input closed (EOF)"),
    }
}
