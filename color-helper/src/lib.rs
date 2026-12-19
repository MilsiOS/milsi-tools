pub mod color;
pub mod style;
pub mod paint;

pub use color::Color;
pub use style::Style;
pub use paint::{
    paint, paint_bg, paint_style, paint_full, paint_full_bg,
    bold, dim, italic, underline, strike,
    red, green, yellow, blue, magenta, cyan, white, gray,
};