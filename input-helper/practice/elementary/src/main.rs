use input_helper::{input_int_loop, input_yes_no};

fn main() {
    let n = input_int_loop("Enter a positive number: ");
    if n < 0 {
        println!("Not positive — try again next time");
    }
    if input_yes_no("Continue? (yes/no): ") {
        println!("Continuing with {}", n);
    } else {
        println!("Stopped");
    }
}
