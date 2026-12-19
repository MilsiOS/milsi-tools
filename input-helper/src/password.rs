//! Password input that does not echo what the user types.
//!
//! These helpers use `rpassword`, which reads from the terminal with echo
//! turned off. If standard input is not a terminal, an empty string is returned.

fn read_password(prompt: &str) -> Option<String> {
    rpassword::prompt_password(prompt).ok()
}

/// Ask for a password without showing it on screen.
///
/// Returns an empty string if reading fails or stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_password;
///
/// let password = input_password("Password: ");
/// ```
pub fn input_password(prompt: &str) -> String {
    read_password(prompt).unwrap_or_default()
}

/// Ask for a password and refuse an empty answer.
///
/// Returns an empty string if stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_password_required;
///
/// let password = input_password_required("Password: ");
/// ```
pub fn input_password_required(prompt: &str) -> String {
    loop {
        match read_password(prompt) {
            None => return String::new(),
            Some(s) if !s.is_empty() => return s,
            _ => println!("Error: password cannot be empty."),
        }
    }
}

/// Ask for a password twice and check that both answers match.
///
/// The comparison uses a constant-time check, so the time it takes does not
/// reveal how much of the password was correct. Returns an empty string if
/// stdin is closed.
///
/// ```rust,no_run
/// use input_helper::input_password_confirm;
///
/// let password = input_password_confirm("New password: ");
/// ```
pub fn input_password_confirm(prompt: &str) -> String {
    let first = input_password_required(prompt);
    if first.is_empty() {
        return String::new();
    }
    loop {
        match read_password("Confirm password: ") {
            None => return String::new(),
            Some(s) if crate::security::secure_eq(&s, &first) => return first,
            _ => println!("Error: passwords do not match."),
        }
    }
}
