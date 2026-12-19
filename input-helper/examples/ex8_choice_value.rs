use input_helper::*;

fn main() {
    let opts = ["Coffee", "Tea", "Juice"];
    let drink = input_choice_value("Pick a drink (1-3): ", &opts);
    println!("You picked: {}", drink);
}
