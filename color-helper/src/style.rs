//! Text styles such as bold, italic and underline.

/// A style that changes how terminal text looks.
///
/// ```rust
/// use color_helper::{paint_style, Style};
///
/// let text = paint_style("hello", Style::Bold);
/// assert!(text.contains("hello"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Heavier text, code `1`.
    Bold,
    /// Dimmer text, code `2`.
    Dim,
    /// Slanted text, code `3`.
    Italic,
    /// A line under the text, code `4`.
    Underline,
    /// Blinking text, code `5`. Many terminals ignore this.
    Blink,
    /// Swap foreground and background colors, code `7`.
    Reverse,
    /// Hide the text, code `8`.
    Hidden,
    /// A line through the text, code `9`.
    Strike,
}

impl Style {
    /// Return the escape code for this style, without `ESC[` and `m`.
    ///
    /// ```rust
    /// use color_helper::Style;
    ///
    /// assert_eq!(Style::Bold.code(), "1");
    /// assert_eq!(Style::Strike.code(), "9");
    /// ```
    pub fn code(&self) -> &'static str {
        match self {
            Style::Bold => "1",
            Style::Dim => "2",
            Style::Italic => "3",
            Style::Underline => "4",
            Style::Blink => "5",
            Style::Reverse => "7",
            Style::Hidden => "8",
            Style::Strike => "9",
        }
    }
}
