use input_helper::*;

fn main() {
    let drinks = ["Coffee", "Tea", "Juice"];
    let index = input_choice("Pick a drink (1-3): ", &drinks);
    println!("You picked: {}", drinks[index]);
}
