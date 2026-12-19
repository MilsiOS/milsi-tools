use color_helper::{paint_bg, paint_full, Color, Style};

fn main() {
    println!("{}", paint_bg("bg red", Color::Red));
    println!("{}", paint_full("bold cyan", Color::Cyan, Style::Bold));
}
