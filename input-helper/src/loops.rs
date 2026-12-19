//! Helpers that keep asking until the answer is valid.
//!
//! Each function prints an error message and asks again after bad input. When
//! stdin is closed they return a safe default so a piped program never hangs.
//!
//! ```rust,no_run
//! use input_helper::{input_choice, input_int_loop};
//!
//! let amount = input_int_loop("Amount: ");
//! let drinks = [" Tea", " Coffee", " Water"];
//! let index = input_choice("Pick a drink (1-3): ", &drinks);
//! ```

use crate::io_utils::input_opt;

/// Keep asking until the answer is a whole number.
///
/// Returns `0` if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_int_loop;
///
/// let age = input_int_loop("Age: ");
/// ```
pub fn input_int_loop(prompt: &str) -> i64 {
    loop {
        match input_opt(prompt) {
            None => return 0,
            Some(s) => {
                if let Ok(v) = s.parse() {
                    return v;
                }
            }
        }
        println!("Error: enter a whole number.");
    }
}

/// Keep asking until the answer is a decimal number.
///
/// Returns `0.0` if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_f64_loop;
///
/// let weight = input_f64_loop("Weight: ");
/// ```
pub fn input_f64_loop(prompt: &str) -> f64 {
    loop {
        match input_opt(prompt) {
            None => return 0.0,
            Some(s) => {
                if let Ok(v) = s.parse() {
                    return v;
                }
            }
        }
        println!("Error: enter a number.");
    }
}

/// Keep asking until the answer is a whole number inside `min..=max`.
///
/// Both ends are allowed. Returns `min` if stdin is closed.
///
/// # Panics
///
/// Panics if `min` is greater than `max`.
///
/// ```rust,no_run
/// use input_helper::input_int_in_range;
///
/// let age = input_int_in_range("Age (0-120): ", 0, 120);
/// ```
pub fn input_int_in_range(prompt: &str, min: i64, max: i64) -> i64 {
    assert!(min <= max, "input_int_in_range: min must be <= max");
    loop {
        match input_opt(prompt) {
            None => return min,
            Some(s) => {
                if let Ok(v) = s.parse::<i64>()
                    && (min..=max).contains(&v)
                {
                    return v;
                }
            }
        }
        println!("Error: enter a number from {} to {}.", min, max);
    }
}

/// Keep asking until the answer is not empty.
///
/// Returns an empty string if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_required;
///
/// let name = input_required("Name: ");
/// ```
pub fn input_required(prompt: &str) -> String {
    loop {
        match input_opt(prompt) {
            None => return String::new(),
            Some(s) if !s.is_empty() => return s,
            _ => println!("Error: field cannot be empty."),
        }
    }
}

/// Ask the user to choose an item by its number.
///
/// The result is a zero-based index into `options`, so you usually pass it
/// straight to indexing. Returns `0` if stdin is closed.
///
/// # Panics
///
/// Panics if `options` is empty.
///
/// ```rust,no_run
/// use input_helper::input_choice;
///
/// let drinks = ["Tea", "Coffee", "Water"];
/// let index = input_choice("Pick a drink (1-3): ", &drinks);
/// println!("You picked {}", drinks[index]);
/// ```
pub fn input_choice(prompt: &str, options: &[&str]) -> usize {
    assert!(!options.is_empty(), "input_choice: options cannot be empty");
    loop {
        match input_opt(prompt) {
            None => return 0,
            Some(s) => {
                if let Ok(n) = s.parse::<usize>()
                    && (1..=options.len()).contains(&n)
                {
                    return n - 1;
                }
            }
        }
        println!("Error: enter a number from 1 to {}.", options.len());
    }
}

/// Ask the user to choose an item and return the item itself.
///
/// This is a thin wrapper around [`input_choice`]. Returns the first item if
/// stdin is closed.
///
/// # Panics
///
/// Panics if `options` is empty.
///
/// ```rust,no_run
/// use input_helper::input_choice_value;
///
/// let drinks = ["Tea", "Coffee", "Water"];
/// let drink = input_choice_value("Pick a drink (1-3): ", &drinks);
/// println!("You picked {}", drink);
/// ```
pub fn input_choice_value<'a>(prompt: &str, options: &'a [&'a str]) -> &'a str {
    assert!(
        !options.is_empty(),
        "input_choice_value: options cannot be empty"
    );
    options[input_choice(prompt, options)]
}

/// Keep asking until the answer is yes or no.
///
/// `y`, `yes`, `1` and `true` mean yes; `n`, `no`, `0` and `false` mean no.
/// Case is ignored. Returns `false` if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_yes_no;
///
/// if input_yes_no("Delete the file? ") {
///     println!("Deleting.");
/// }
/// ```
pub fn input_yes_no(prompt: &str) -> bool {
    loop {
        match input_opt(prompt) {
            None => return false,
            Some(s) => match s.to_lowercase().as_str() {
                "y" | "yes" | "1" | "true" => return true,
                "n" | "no" | "0" | "false" => return false,
                _ => println!("Error: enter yes or no."),
            },
        }
    }
}

/// Keep asking until the answer can be parsed as `T`.
///
/// `T` must also implement [`Default`], because that value is returned when
/// stdin is closed. The `err` text is printed after every failed attempt.
///
/// ```rust,no_run
/// use input_helper::input_parse_loop;
///
/// let port: u16 = input_parse_loop("Port: ", "Enter a port from 0 to 65535");
/// ```
pub fn input_parse_loop<T: std::str::FromStr + Default>(prompt: &str, err: &str) -> T {
    loop {
        match input_opt(prompt) {
            None => return T::default(),
            Some(s) => {
                if let Ok(v) = s.parse() {
                    return v;
                }
            }
        }
        println!("{}", err);
    }
}
