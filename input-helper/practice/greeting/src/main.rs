use input_helper::*;

fn main() {
    let name = input_required("Your name: ");
    let age = input_int_loop("Your age: ");
    println!("Hello, {}! You are {} years old.", name, age);
}