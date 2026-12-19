pub mod color;
pub mod style;
pub mod paint;

pub use color::Color;
pub use style::Style;
pub use paint::{
    paint, paint_bg, paint_rgb, paint_bg_rgb, paint_style, paint_styles,
    paint_full, paint_full_bg, strip_ansi,
    bold, dim, italic, underline, strike, blink, reverse, hidden,
    red, green, yellow, blue, magenta, cyan, white, gray,
};