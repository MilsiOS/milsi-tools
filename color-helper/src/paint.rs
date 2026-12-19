use crate::color::Color;
use crate::style::Style;

const RESET: &str = "\x1b[0m";

pub fn paint(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.code(), text, RESET)
}

pub fn paint_bg(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.bg_code(), text, RESET)
}

pub fn paint_bg_rgb(text: &str, r: u8, g: u8, b: u8) -> String {
    paint_bg(text, Color::Rgb(r, g, b))
}

pub fn paint_rgb(text: &str, r: u8, g: u8, b: u8) -> String {
    paint(text, Color::Rgb(r, g, b))
}

pub fn paint_style(text: &str, style: Style) -> String {
    format!("\x1b[{}m{}{}", style.code(), text, RESET)
}

pub fn paint_styles(text: &str, styles: &[Style]) -> String {
    if styles.is_empty() {
        return text.to_string();
    }
    let codes: Vec<&str> = styles.iter().map(Style::code).collect();
    format!("\x1b[{}m{}{}", codes.join(";"), text, RESET)
}

pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'[') {
            chars.next();
            for inner in chars.by_ref() {
                if ('@'..='~').contains(&inner) {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn paint_full(text: &str, color: Color, style: Style) -> String {
    format!("\x1b[{};{}m{}{}", style.code(), color.code(), text, RESET)
}

pub fn paint_full_bg(text: &str, color: Color, bg: Color, style: Style) -> String {
    format!(
        "\x1b[{};{};{}m{}{}",
        style.code(),
        color.code(),
        bg.bg_code(),
        text,
        RESET
    )
}

pub fn sanitize(text: &str) -> String {
    strip_ansi(text)
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

pub fn bold(text: &str) -> String {
    paint_style(text, Style::Bold)
}

pub fn dim(text: &str) -> String {
    paint_style(text, Style::Dim)
}

pub fn italic(text: &str) -> String {
    paint_style(text, Style::Italic)
}

pub fn underline(text: &str) -> String {
    paint_style(text, Style::Underline)
}

pub fn strike(text: &str) -> String {
    paint_style(text, Style::Strike)
}

pub fn blink(text: &str) -> String {
    paint_style(text, Style::Blink)
}

pub fn reverse(text: &str) -> String {
    paint_style(text, Style::Reverse)
}

pub fn hidden(text: &str) -> String {
    paint_style(text, Style::Hidden)
}

pub fn red(text: &str) -> String {
    paint(text, Color::Red)
}

pub fn green(text: &str) -> String {
    paint(text, Color::Green)
}

pub fn yellow(text: &str) -> String {
    paint(text, Color::Yellow)
}

pub fn blue(text: &str) -> String {
    paint(text, Color::Blue)
}

pub fn magenta(text: &str) -> String {
    paint(text, Color::Magenta)
}

pub fn cyan(text: &str) -> String {
    paint(text, Color::Cyan)
}

pub fn white(text: &str) -> String {
    paint(text, Color::White)
}

pub fn gray(text: &str) -> String {
    paint(text, Color::BrightBlack)
}
