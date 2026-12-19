use input_helper::*;

fn main() {
    let mut score = 0;
    let a = input("2 + 2 = ");
    if a == "4" { score += 1; }
    let b = input("Capital of France: ");
    if b.eq_ignore_ascii_case("paris") { score += 1; }
    let c = input_yes_no("Is Rust fast? (yes/no): ");
    if c { score += 1; }
    println!("Your score: {}/3", score);
}