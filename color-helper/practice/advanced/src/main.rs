use color_helper::{paint, paint_bg, Color};

fn main() {
    let palette = [
        Color::Black, Color::Red, Color::Green, Color::Yellow,
        Color::Blue, Color::Magenta, Color::Cyan, Color::White,
        Color::BrightBlack, Color::BrightRed, Color::BrightGreen,
        Color::BrightYellow, Color::BrightBlue, Color::BrightMagenta,
        Color::BrightCyan, Color::BrightWhite,
    ];
    for color in palette {
        println!("{} {}", paint("FG", color), paint_bg("BG", color));
    }
}
