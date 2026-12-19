use crate::io_utils::input;
use crate::parse::{input_int, input_f64, input_parse};

pub fn input_int_loop(prompt: &str) -> i64 {
    loop {
        if let Some(v) = input_int(prompt) { return v; }
        println!("Error: enter a whole number.");
    }
}

pub fn input_f64_loop(prompt: &str) -> f64 {
    loop {
        if let Some(v) = input_f64(prompt) { return v; }
        println!("Error: enter a number.");
    }
}

pub fn input_required(prompt: &str) -> String {
    loop {
        let s = input(prompt);
        if !s.is_empty() { return s; }
        println!("Error: field cannot be empty.");
    }
}

pub fn input_choice(prompt: &str, options: &[&str]) -> usize {
    assert!(!options.is_empty(), "input_choice: options cannot be empty");
    loop {
        let s = input(prompt);
        if let Ok(n) = s.parse::<usize>() {
            if n >= 1 && n <= options.len() { return n - 1; }
        }
        println!("Error: enter a number from 1 to {}.", options.len());
    }
}

pub fn input_choice_value<'a>(prompt: &str, options: &'a [&'a str]) -> &'a str {
    assert!(!options.is_empty(), "input_choice_value: options cannot be empty");
    options[input_choice(prompt, options)]
}

pub fn input_yes_no(prompt: &str) -> bool {
    loop {
        let s = input(prompt).to_lowercase();
        match s.as_str() {
            "y" | "yes" | "1" | "true" => return true,
            "n" | "no" | "0" | "false" => return false,
            _ => println!("Error: enter yes or no."),
        }
    }
}

pub fn input_parse_loop<T: std::str::FromStr>(prompt: &str, err: &str) -> T {
    loop {
        if let Some(v) = input_parse::<T>(prompt) { return v; }
        println!("{}", err);
    }
}