use input_helper::*;

fn main() {
    let items = ["Show date", "Show time", "Exit"];
    loop {
        let choice = input_choice_value("Pick an option (1-3): ", &items);
        match choice {
            "Show date" => println!("Today is a good day."),
            "Show time" => println!("It is always a good time."),
            "Exit" => break,
            _ => {}
        }
    }
}