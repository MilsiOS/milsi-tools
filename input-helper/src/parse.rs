//! Read one value and convert it to a Rust type.
//!
//! These helpers ask once. If the answer cannot be parsed they return `None`.
//! When you want to keep asking, use a `*_loop` helper from the crate root.
//!
//! ```rust,no_run
//! use input_helper::{input_f64, input_int};
//!
//! let count = input_int("Count: ").unwrap_or(0);
//! let price = input_f64("Price: ").unwrap_or(0.0);
//! ```

use crate::io_utils::input;
use std::str::FromStr;

/// Read a line and parse it as an `i64`.
///
/// Returns `None` for empty input, text or a number outside the `i64` range.
///
/// ```rust,no_run
/// use input_helper::input_int;
///
/// let age = input_int("Age: ");
/// ```
pub fn input_int(prompt: &str) -> Option<i64> {
    input(prompt).parse().ok()
}

/// Read a line and parse it as an `f64`.
///
/// ```rust,no_run
/// use input_helper::input_f64;
///
/// let height = input_f64("Height in metres: ");
/// ```
pub fn input_f64(prompt: &str) -> Option<f64> {
    input(prompt).parse().ok()
}

/// Read a line and interpret it as yes or no.
///
/// `y`, `yes`, `1` and `true` mean yes, ignoring case. Everything else means no.
/// This never fails, so an empty answer is treated as no.
///
/// ```rust,no_run
/// use input_helper::input_bool;
///
/// if input_bool("Continue? ") {
///     println!("Continuing.");
/// }
/// ```
pub fn input_bool(prompt: &str) -> bool {
    let s = input(prompt).to_lowercase();
    matches!(s.as_str(), "y" | "yes" | "1" | "true")
}

/// Read a single character.
///
/// Returns `None` if the answer contains zero characters or more than one.
/// Spaces are removed by [`input`] before counting.
///
/// ```rust,no_run
/// use input_helper::input_char;
///
/// match input_char("Grade (A/B/C): ") {
///     Some(c) => println!("You chose {}", c),
///     None => println!("Type exactly one character."),
/// }
/// ```
pub fn input_char(prompt: &str) -> Option<char> {
    let s = input(prompt);
    let mut chars = s.chars();
    let c = chars.next()?;
    if chars.next().is_none() {
        Some(c)
    } else {
        None
    }
}

/// Read a line and parse it as any type that implements [`FromStr`].
///
/// This is useful for your own types and for standard types such as `u16`.
///
/// ```rust,no_run
/// use input_helper::input_parse;
///
/// let port: Option<u16> = input_parse("Port: ");
/// ```
pub fn input_parse<T: FromStr>(prompt: &str) -> Option<T> {
    input(prompt).parse().ok()
}

/// Read a line and parse it as an `i32`.
///
/// ```rust,no_run
/// use input_helper::input_i32;
///
/// let value = input_i32("Number: ");
/// ```
pub fn input_i32(prompt: &str) -> Option<i32> {
    input_parse(prompt)
}

/// Read a line and parse it as a `u32`.
///
/// ```rust,no_run
/// use input_helper::input_u32;
///
/// let value = input_u32("Count: ");
/// ```
pub fn input_u32(prompt: &str) -> Option<u32> {
    input_parse(prompt)
}

/// Read a line and parse it as a `u64`.
///
/// ```rust,no_run
/// use input_helper::input_u64;
///
/// let value = input_u64("Big count: ");
/// ```
pub fn input_u64(prompt: &str) -> Option<u64> {
    input_parse(prompt)
}

/// Read a line and parse it as a `usize`.
///
/// This is the type to use for indexes and lengths.
///
/// ```rust,no_run
/// use input_helper::input_usize;
///
/// let index = input_usize("Index: ");
/// ```
pub fn input_usize(prompt: &str) -> Option<usize> {
    input_parse(prompt)
}
