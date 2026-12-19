use input_helper::{input_bool, input_choice_value, input_f64_loop, input_opt};

fn main() {
    let modes = ["fast", "slow", "safe"];
    let mode = input_choice_value("Mode (1-3): ", &modes);
    let ratio = input_f64_loop("Ratio: ");
    let flag = input_bool("Enable? (yes/no): ");
    let note = input_opt("Note (optional): ");
    println!("mode={} ratio={} enabled={} note={:?}", mode, ratio, flag, note);
}
