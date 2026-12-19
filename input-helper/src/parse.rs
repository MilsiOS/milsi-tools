use crate::io_utils::input;
use std::str::FromStr;

pub fn input_int(prompt: &str) -> Option<i64> {
    input(prompt).parse().ok()
}

pub fn input_f64(prompt: &str) -> Option<f64> {
    input(prompt).parse().ok()
}

pub fn input_bool(prompt: &str) -> bool {
    let s = input(prompt).to_lowercase();
    matches!(s.as_str(), "y" | "yes" | "1" | "true")
}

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

pub fn input_parse<T: FromStr>(prompt: &str) -> Option<T> {
    input(prompt).parse().ok()
}

pub fn input_i32(prompt: &str) -> Option<i32> {
    input_parse(prompt)
}

pub fn input_u32(prompt: &str) -> Option<u32> {
    input_parse(prompt)
}

pub fn input_u64(prompt: &str) -> Option<u64> {
    input_parse(prompt)
}

pub fn input_usize(prompt: &str) -> Option<usize> {
    input_parse(prompt)
}
