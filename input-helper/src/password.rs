fn read_password(prompt: &str) -> Option<String> {
    rpassword::prompt_password(prompt).ok()
}

pub fn input_password(prompt: &str) -> String {
    read_password(prompt).unwrap_or_default()
}

pub fn input_password_required(prompt: &str) -> String {
    loop {
        match read_password(prompt) {
            None => return String::new(),
            Some(s) if !s.is_empty() => return s,
            _ => println!("Error: password cannot be empty."),
        }
    }
}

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
