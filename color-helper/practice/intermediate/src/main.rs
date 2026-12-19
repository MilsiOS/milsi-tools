use color_helper::{paint, Color};

fn main() {
    let colors = [Color::Red, Color::Green, Color::Yellow, Color::Blue];
    for (i, c) in colors.iter().enumerate() {
        println!("{}", paint(&format!("line {}", i + 1), *c));
    }
    println!("{}", paint("custom rgb", Color::Rgb(255, 128, 0)));
}
