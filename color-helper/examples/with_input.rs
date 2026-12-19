use color_helper::*;
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("{}", green(&format!("Hello, {}!", name)));

    let age = input_int_loop("Your age: ");
    if age >= 18 {
        println!("{}", cyan("Welcome!"));
    } else {
        println!("{}", yellow("Too young."));
    }

    let ok = input_yes_no("Continue? (yes/no): ");
    if ok {
        println!("{}", bold("Continuing..."));
    } else {
        println!("{}", red("Stopped."));
    }
}
