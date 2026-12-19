//! Easy console input for Rust.
//!
//! This crate reads from standard input and turns text into the type you need.
//! It is meant for small command-line programs, quizzes and learning projects.
//!
//! # Where to start
//!
//! Use [`input`] for plain text, [`input_int`] for a number, and one of the
//! `*_loop` helpers when you want to keep asking until the user types something
//! valid.
//!
//! ```rust,no_run
//! use input_helper::*;
//!
//! let name = input("Your name: ");
//! let age = input_int_loop("Your age: ");
//! println!("Hello, {}! You are {} years old.", name, age);
//! ```
//!
//! # Groups of functions
//!
//! - Output: [`print!`] for formatted lines and prompts.
//! - Text: [`input`], [`input_raw`], [`input_line`], [`input_opt`], [`input_line_opt`].
//! - One value: [`input_int`], [`input_f64`], [`input_bool`], [`input_char`], [`input_parse`].
//! - Keep asking: [`input_int_loop`], [`input_f64_loop`], [`input_int_in_range`],
//!   [`input_required`], [`input_choice`], [`input_yes_no`], [`input_parse_loop`].
//! - Passwords: [`input_password`], [`input_password_required`], [`input_password_confirm`].
//! - Hashing: [`sha1_hex`], [`sha256_hex`], [`sha1_verify`], [`sha256_verify`], [`secure_eq`].
//!
//! # End of input
//!
//! When standard input is closed, for example because the program is piped from
//! an empty file, the loop helpers stop and return a safe default instead of
//! waiting forever. Use [`input_opt`] or [`input_line_opt`] if you need to tell
//! "no more input" apart from an empty line.

mod io_utils;
mod loops;
mod output;
mod parse;
mod password;
pub mod security;

pub use io_utils::{input, input_line, input_line_opt, input_opt, input_raw};
pub use loops::{
    input_choice, input_choice_value, input_f64_loop, input_int_in_range, input_int_loop,
    input_parse_loop, input_required, input_yes_no,
};
pub use parse::{
    input_bool, input_char, input_f64, input_i32, input_int, input_parse, input_u32, input_u64,
    input_usize,
};
pub use password::{input_password, input_password_confirm, input_password_required};
pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};
