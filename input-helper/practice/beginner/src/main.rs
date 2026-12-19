use input_helper::{input, input_int};

fn main() {
    let name = input("Name: ");
    let age = input_int("Age: ");
    match age {
        Some(age) => println!("{} is {} years old", name, age),
        None => println!("Invalid age"),
    }
}
