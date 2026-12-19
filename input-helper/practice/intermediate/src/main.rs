use input_helper::{input_choice, input_required};

fn main() {
    let options = ["Read", "Write", "Exit"];
    let name = input_required("Your name: ");
    let choice = input_choice("Pick 1-3: ", &options);
    println!("{}, you picked: {}", name, options[choice]);
}
