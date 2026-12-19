pub fn input_password(prompt: &str) -> String {
    match rpassword::prompt_password(prompt) {
        Ok(s) => s,
        Err(_) => String::new(),
    }
}

pub fn input_password_required(prompt: &str) -> String {
    loop {
        let s = input_password(prompt);
        if !s.is_empty() {
            return s;
        }
        println!("Error: password cannot be empty.");
    }
}