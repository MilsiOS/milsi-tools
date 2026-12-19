use color_helper::{paint_full_bg, Color, Style};

fn badge(text: &str, color: Color, bg: Color, style: Style) -> String {
    paint_full_bg(text, color, bg, style)
}

fn main() {
    println!("{}", badge("OK", Color::White, Color::Green, Style::Bold));
    println!("{}", badge("WARN", Color::Black, Color::Yellow, Style::Dim));
}
