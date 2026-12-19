//! ANSI colors and styles for terminal output.
//!
//! This crate builds the escape codes that terminals use to color text. It does
//! not print anything: each function returns a [`String`] that you can pass to
//! `println!` or store in a variable.
//!
//! ```rust
//! use color_helper::{bold, green, red};
//!
//! println!("{}", red("Error!"));
//! println!("{}", green("Success!"));
//! println!("{}", bold("Important"));
//! ```
//!
//! # What you can do
//!
//! - Named colors such as [`red`], [`blue`] and [`gray`], plus all bright variants.
//! - Background colors with [`paint_bg`].
//! - True RGB colors with [`paint_rgb`] and [`paint_bg_rgb`].
//! - Your own colors from hex strings with [`Color::from_hex`] and [`PaintExt`].
//! - Text styles such as [`bold`], [`underline`] and [`blink`].
//! - Several styles at once with [`paint_styles`].
//! - Remove codes with [`strip_ansi`] and clean untrusted text with [`sanitize`].
//! - Hash and compare secrets with [`sha256_hex`] and [`secure_eq`].
//!
//! # Beginner note
//!
//! Terminal colors are just special characters inside a string. If you print a
//! colored string to a file, those characters are still there. Use
//! [`strip_ansi`] when you want the plain text back.

pub mod color;
pub mod paint;
pub mod security;
pub mod style;

pub use color::Color;
pub use paint::{
    PaintExt, blink, blue, bold, cyan, dim, gray, green, hidden, italic, magenta, paint, paint_bg,
    paint_bg_rgb, paint_full, paint_full_bg, paint_rgb, paint_style, paint_styles, red, reverse,
    sanitize, strike, strip_ansi, underline, white, yellow,
};
pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};
pub use style::Style;
