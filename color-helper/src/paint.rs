use crate::color::Color;
use crate::style::Style;

const RESET: &str = "\x1b[0m";

pub fn paint(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.code(), text, RESET)
}

pub fn paint_bg(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.bg_code(), text, RESET)
}

pub fn paint_style(text: &str, style: Style) -> String {
    format!("\x1b[{}m{}{}", style.code(), text, RESET)
}

pub fn paint_full(text: &str, color: Color, style: Style) -> String {
    format!("\x1b[{};{}m{}{}", style.code(), color.code(), text, RESET)
}

pub fn paint_full_bg(text: &str, color: Color, bg: Color, style: Style) -> String {
    format!("\x1b[{};{};{}m{}{}", style.code(), color.code(), bg.bg_code(), text, RESET)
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