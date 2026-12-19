//! Functions that read raw text from standard input.
//!
//! Every function here prints a prompt first, except [`input_line`] and
//! [`input_line_opt`]. A prompt is just a short question such as `"Name: "`.
//! Reading from a terminal is slow, so the prompt is flushed before waiting.

use std::io::{self, Write};

/// Ask a question and return the answer without leading or trailing spaces.
///
/// If reading fails or stdin is closed, an empty string is returned.
///
/// ```rust,no_run
/// use input_helper::input;
///
/// let city = input("City: ");
/// println!("You live in {}.", city);
/// ```
pub fn input(prompt: &str) -> String {
    std::print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    if io::stdin().read_line(&mut s).is_err() {
        return String::new();
    }
    s.trim().to_string()
}

/// Ask a question and return the answer exactly as typed.
///
/// The trailing newline is kept. Use [`input`] when you want clean text.
///
/// ```rust,no_run
/// use input_helper::input_raw;
///
/// let line = input_raw("Type something: ");
/// println!("You typed {:?}", line);
/// ```
pub fn input_raw(prompt: &str) -> String {
    std::print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    if io::stdin().read_line(&mut s).is_err() {
        return String::new();
    }
    s
}

/// Read one line without printing a prompt and trim it.
///
/// Returns an empty string if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_line;
///
/// let line = input_line();
/// ```
pub fn input_line() -> String {
    let mut s = String::new();
    if io::stdin().read_line(&mut s).is_err() {
        return String::new();
    }
    s.trim().to_string()
}

/// Read one line without a prompt, returning `None` when stdin is closed.
///
/// An empty line is `Some(String::new())`. Use this when an empty answer is
/// different from no answer at all.
///
/// ```rust,no_run
/// use input_helper::input_line_opt;
///
/// match input_line_opt() {
///     Some(line) => println!("Got: {}", line),
///     None => println!("Input ended."),
/// }
/// ```
pub fn input_line_opt() -> Option<String> {
    let mut s = String::new();
    match io::stdin().read_line(&mut s) {
        Ok(0) => None,
        Ok(_) => Some(s.trim().to_string()),
        Err(_) => None,
    }
}

/// Ask a question, returning `None` when stdin is closed.
///
/// The text is trimmed. This is the safe counterpart of [`input`].
///
/// ```rust,no_run
/// use input_helper::input_opt;
///
/// if let Some(name) = input_opt("Name: ") {
///     println!("Hello, {}!", name);
/// }
/// ```
pub fn input_opt(prompt: &str) -> Option<String> {
    std::print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    match io::stdin().read_line(&mut s) {
        Ok(0) => None,
        Ok(_) => Some(s.trim().to_string()),
        Err(_) => None,
    }
}
