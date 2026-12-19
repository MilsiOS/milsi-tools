//! Colors that can be used for text or background.

/// A terminal color: one of sixteen named colors or a true RGB value.
///
/// ```rust
/// use color_helper::{paint, Color};
///
/// let text = paint("hello", Color::Green);
/// assert!(text.contains("hello"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    /// Black, foreground code `30`.
    Black,
    /// Red, foreground code `31`.
    Red,
    /// Green, foreground code `32`.
    Green,
    /// Yellow, foreground code `33`.
    Yellow,
    /// Blue, foreground code `34`.
    Blue,
    /// Magenta, foreground code `35`.
    Magenta,
    /// Cyan, foreground code `36`.
    Cyan,
    /// White, foreground code `37`.
    White,
    /// Bright black, usually dark gray. Foreground code `90`.
    BrightBlack,
    /// Bright red, foreground code `91`.
    BrightRed,
    /// Bright green, foreground code `92`.
    BrightGreen,
    /// Bright yellow, foreground code `93`.
    BrightYellow,
    /// Bright blue, foreground code `94`.
    BrightBlue,
    /// Bright magenta, foreground code `95`.
    BrightMagenta,
    /// Bright cyan, foreground code `96`.
    BrightCyan,
    /// Bright white, foreground code `97`.
    BrightWhite,
    /// A true color made of red, green and blue bytes from `0` to `255`.
    Rgb(u8, u8, u8),
}

impl Color {
    /// Build a true RGB color.
    ///
    /// This is the same as writing `Color::Rgb(r, g, b)`.
    ///
    /// ```rust
    /// use color_helper::Color;
    ///
    /// let orange = Color::from_rgb(255, 128, 0);
    /// assert_eq!(orange, Color::Rgb(255, 128, 0));
    /// ```
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Color::Rgb(r, g, b)
    }

    /// Build a true RGB color from a hex string.
    ///
    /// Accepts `#FFF`, `FFF`, `#FFFFFF` and `FFFFFF`. Letters may be upper or
    /// lower case. A three-digit value is expanded by repeating each digit,
    /// so `#ABC` means `AABBCC`.
    ///
    /// Returns an error if the string has the wrong length or contains a
    /// character that is not a hex digit.
    ///
    /// ```rust
    /// use color_helper::Color;
    ///
    /// assert_eq!(Color::from_hex("#fff"), Ok(Color::Rgb(255, 255, 255)));
    /// assert_eq!(Color::from_hex("FF0000"), Ok(Color::Rgb(255, 0, 0)));
    /// assert_eq!(Color::from_hex("#abc"), Ok(Color::Rgb(170, 187, 204)));
    /// assert!(Color::from_hex("#12").is_err());
    /// assert!(Color::from_hex("#gggggg").is_err());
    /// ```
    pub fn from_hex(input: &str) -> Result<Color, String> {
        let digits = input.strip_prefix('#').unwrap_or(input);
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("invalid hex color '{}'", input));
        }
        let parse = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&digits[range], 16)
                .map_err(|_| format!("invalid hex color '{}'", input))
        };
        match digits.len() {
            3 => {
                let r = parse(0..1)?;
                let g = parse(1..2)?;
                let b = parse(2..3)?;
                Ok(Color::Rgb(r * 17, g * 17, b * 17))
            }
            6 => {
                let r = parse(0..2)?;
                let g = parse(2..4)?;
                let b = parse(4..6)?;
                Ok(Color::Rgb(r, g, b))
            }
            _ => Err(format!(
                "invalid hex color '{}': expected 3 or 6 hex digits",
                input
            )),
        }
    }

    /// Return the foreground escape code, without the surrounding `ESC[` and `m`.
    ///
    /// For `Color::Rgb` the result contains several numbers joined by `;`.
    ///
    /// ```rust
    /// use color_helper::Color;
    ///
    /// assert_eq!(Color::Red.code(), "31");
    /// assert_eq!(Color::Rgb(1, 2, 3).code(), "38;2;1;2;3");
    /// ```
    pub fn code(&self) -> String {
        match self {
            Color::Black => "30".to_string(),
            Color::Red => "31".to_string(),
            Color::Green => "32".to_string(),
            Color::Yellow => "33".to_string(),
            Color::Blue => "34".to_string(),
            Color::Magenta => "35".to_string(),
            Color::Cyan => "36".to_string(),
            Color::White => "37".to_string(),
            Color::BrightBlack => "90".to_string(),
            Color::BrightRed => "91".to_string(),
            Color::BrightGreen => "92".to_string(),
            Color::BrightYellow => "93".to_string(),
            Color::BrightBlue => "94".to_string(),
            Color::BrightMagenta => "95".to_string(),
            Color::BrightCyan => "96".to_string(),
            Color::BrightWhite => "97".to_string(),
            Color::Rgb(r, g, b) => format!("38;2;{};{};{}", r, g, b),
        }
    }

    /// Return the background escape code, without the surrounding `ESC[` and `m`.
    ///
    /// ```rust
    /// use color_helper::Color;
    ///
    /// assert_eq!(Color::Blue.bg_code(), "44");
    /// assert_eq!(Color::Rgb(1, 2, 3).bg_code(), "48;2;1;2;3");
    /// ```
    pub fn bg_code(&self) -> String {
        match self {
            Color::Black => "40".to_string(),
            Color::Red => "41".to_string(),
            Color::Green => "42".to_string(),
            Color::Yellow => "43".to_string(),
            Color::Blue => "44".to_string(),
            Color::Magenta => "45".to_string(),
            Color::Cyan => "46".to_string(),
            Color::White => "47".to_string(),
            Color::BrightBlack => "100".to_string(),
            Color::BrightRed => "101".to_string(),
            Color::BrightGreen => "102".to_string(),
            Color::BrightYellow => "103".to_string(),
            Color::BrightBlue => "104".to_string(),
            Color::BrightMagenta => "105".to_string(),
            Color::BrightCyan => "106".to_string(),
            Color::BrightWhite => "107".to_string(),
            Color::Rgb(r, g, b) => format!("48;2;{};{};{}", r, g, b),
        }
    }
}
