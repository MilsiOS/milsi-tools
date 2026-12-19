use input_helper::{input_line, print};

fn main() {
    print!("Welcome!");
    print!("Your name: ");
    let name = input_line();
    print!("Hello, ");
    print!("{name}!\n");
    println!("Done");
}
