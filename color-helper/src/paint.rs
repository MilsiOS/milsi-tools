//! Functions that build colored and styled strings.

use crate::color::Color;
use crate::style::Style;

const RESET: &str = "\x1b[0m";

/// Color the text with a foreground color.
///
/// The result starts with an escape code and ends with a reset code, so the
/// color does not leak into the text that follows.
///
/// ```rust
/// use color_helper::{paint, Color};
///
/// assert_eq!(paint("hi", Color::Red), "\x1b[31mhi\x1b[0m");
/// ```
pub fn paint(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.code(), text, RESET)
}

/// Color the background behind the text.
///
/// ```rust
/// use color_helper::{paint_bg, Color};
///
/// assert_eq!(paint_bg("hi", Color::Blue), "\x1b[44mhi\x1b[0m");
/// ```
pub fn paint_bg(text: &str, color: Color) -> String {
    format!("\x1b[{}m{}{}", color.bg_code(), text, RESET)
}

/// Color the background with a true RGB color.
///
/// Each component is a byte from `0` to `255`.
///
/// ```rust
/// use color_helper::paint_bg_rgb;
///
/// let text = paint_bg_rgb("hi", 20, 40, 60);
/// assert!(text.contains("hi"));
/// ```
pub fn paint_bg_rgb(text: &str, r: u8, g: u8, b: u8) -> String {
    paint_bg(text, Color::Rgb(r, g, b))
}

/// Color the text with a true RGB color.
///
/// ```rust
/// use color_helper::paint_rgb;
///
/// let text = paint_rgb("hi", 255, 128, 0);
/// assert!(text.contains("hi"));
/// ```
pub fn paint_rgb(text: &str, r: u8, g: u8, b: u8) -> String {
    paint(text, Color::Rgb(r, g, b))
}

/// Apply one text style.
///
/// Use [`paint_styles`] when you need more than one style.
///
/// ```rust
/// use color_helper::{paint_style, Style};
///
/// assert_eq!(paint_style("hi", Style::Bold), "\x1b[1mhi\x1b[0m");
/// ```
pub fn paint_style(text: &str, style: Style) -> String {
    format!("\x1b[{}m{}{}", style.code(), text, RESET)
}

/// Apply several styles to the same text.
///
/// An empty list returns the text unchanged, with no escape codes.
///
/// ```rust
/// use color_helper::{paint_styles, Style};
///
/// assert_eq!(paint_styles("hi", &[Style::Bold, Style::Underline]), "\x1b[1;4mhi\x1b[0m");
/// assert_eq!(paint_styles("hi", &[]), "hi");
/// ```
pub fn paint_styles(text: &str, styles: &[Style]) -> String {
    if styles.is_empty() {
        return text.to_string();
    }
    let codes: Vec<&str> = styles.iter().map(Style::code).collect();
    format!("\x1b[{}m{}{}", codes.join(";"), text, RESET)
}

/// Remove ANSI escape sequences from a string.
///
/// This is useful for logs and tests, where escape characters are unwanted.
///
/// ```rust
/// use color_helper::{red, strip_ansi};
///
/// assert_eq!(strip_ansi(&red("error")), "error");
/// ```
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

/// Apply a foreground color and a style at the same time.
///
/// ```rust
/// use color_helper::{paint_full, Color, Style};
///
/// assert_eq!(paint_full("hi", Color::Green, Style::Bold), "\x1b[1;32mhi\x1b[0m");
/// ```
pub fn paint_full(text: &str, color: Color, style: Style) -> String {
    format!("\x1b[{};{}m{}{}", style.code(), color.code(), text, RESET)
}

/// Apply a foreground color, a background color and a style at the same time.
///
/// ```rust
/// use color_helper::{paint_full_bg, Color, Style};
///
/// let text = paint_full_bg("hi", Color::White, Color::Blue, Style::Bold);
/// assert!(text.contains("hi"));
/// ```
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

/// Remove escape sequences and other control characters from untrusted text.
///
/// Newlines and tabs are kept. Use this before printing text that came from a
/// user, a file or the network.
///
/// ```rust
/// use color_helper::sanitize;
///
/// assert_eq!(sanitize("\x1b[31mhi\x1b[0m\x00"), "hi");
/// ```
pub fn sanitize(text: &str) -> String {
    strip_ansi(text)
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

/// Make text bold. Short form of `paint_style(text, Style::Bold)`.
///
/// ```rust
/// use color_helper::bold;
///
/// assert_eq!(bold("hi"), "\x1b[1mhi\x1b[0m");
/// ```
pub fn bold(text: &str) -> String {
    paint_style(text, Style::Bold)
}

/// Make text dim.
pub fn dim(text: &str) -> String {
    paint_style(text, Style::Dim)
}

/// Make text italic.
pub fn italic(text: &str) -> String {
    paint_style(text, Style::Italic)
}

/// Underline text.
pub fn underline(text: &str) -> String {
    paint_style(text, Style::Underline)
}

/// Strike through text.
pub fn strike(text: &str) -> String {
    paint_style(text, Style::Strike)
}

/// Make text blink. Many terminals ignore this style.
pub fn blink(text: &str) -> String {
    paint_style(text, Style::Blink)
}

/// Swap foreground and background colors.
pub fn reverse(text: &str) -> String {
    paint_style(text, Style::Reverse)
}

/// Hide text. Most terminals still allow copying it.
pub fn hidden(text: &str) -> String {
    paint_style(text, Style::Hidden)
}

/// Color text red, often used for errors.
pub fn red(text: &str) -> String {
    paint(text, Color::Red)
}

/// Color text green, often used for success messages.
pub fn green(text: &str) -> String {
    paint(text, Color::Green)
}

/// Color text yellow, often used for warnings.
pub fn yellow(text: &str) -> String {
    paint(text, Color::Yellow)
}

/// Color text blue.
pub fn blue(text: &str) -> String {
    paint(text, Color::Blue)
}

/// Color text magenta.
pub fn magenta(text: &str) -> String {
    paint(text, Color::Magenta)
}

/// Color text cyan.
pub fn cyan(text: &str) -> String {
    paint(text, Color::Cyan)
}

/// Color text white.
pub fn white(text: &str) -> String {
    paint(text, Color::White)
}

/// Color text dark gray, using the bright black code.
pub fn gray(text: &str) -> String {
    paint(text, Color::BrightBlack)
}

/// Extension methods for text that use hex colors.
///
/// Bring the trait into scope, then call `.color()` or `.bg_color()` on any
/// string slice. Both methods accept the same formats as [`Color::from_hex`].
///
/// ```rust
/// use color_helper::PaintExt;
///
/// fn main() -> Result<(), String> {
///     let white = "hello".color("#ffffff")?;
///     let red_bg = "error".bg_color("FF0000")?;
///     assert!(white.contains("hello"));
///     assert!(red_bg.contains("error"));
///     Ok(())
/// }
/// ```
pub trait PaintExt {
    /// Color the text with a foreground hex color.
    ///
    /// ```rust
    /// use color_helper::PaintExt;
    ///
    /// fn main() -> Result<(), String> {
    ///     let text = "hi".color("#0f0")?;
    ///     assert!(text.contains("hi"));
    ///     Ok(())
    /// }
    /// ```
    fn color(&self, hex: &str) -> Result<String, String>;

    /// Color the background behind the text with a hex color.
    ///
    /// ```rust
    /// use color_helper::PaintExt;
    ///
    /// fn main() -> Result<(), String> {
    ///     let text = "hi".bg_color("#ff0000")?;
    ///     assert!(text.contains("hi"));
    ///     Ok(())
    /// }
    /// ```
    fn bg_color(&self, hex: &str) -> Result<String, String>;
}

impl PaintExt for str {
    fn color(&self, hex: &str) -> Result<String, String> {
        Ok(paint(self, Color::from_hex(hex)?))
    }

    fn bg_color(&self, hex: &str) -> Result<String, String> {
        Ok(paint_bg(self, Color::from_hex(hex)?))
    }
}
