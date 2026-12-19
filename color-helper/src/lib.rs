pub mod color;
pub mod paint;
pub mod style;

pub use color::Color;
pub use paint::{
    blink, blue, bold, cyan, dim, gray, green, hidden, italic, magenta, paint, paint_bg,
    paint_bg_rgb, paint_full, paint_full_bg, paint_rgb, paint_style, paint_styles, red, reverse,
    strike, strip_ansi, underline, white, yellow,
};
pub use style::Style;
