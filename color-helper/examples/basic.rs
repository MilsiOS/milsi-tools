use color_helper::*;

fn main() {
    println!("{}", red("Error: something went wrong"));
    println!("{}", green("Success: all good"));
    println!("{}", yellow("Warning: check this"));
    println!("{}", blue("Info: just so you know"));
    println!("{}", bold("Bold text"));
    println!("{}", underline("Underlined text"));
    println!("{}", paint("True color", Color::Rgb(255, 128, 0)));
    println!("{}", paint_bg("On background", Color::White));
}
