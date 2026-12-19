use crate::io_utils::input_opt;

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

pub fn input_required(prompt: &str) -> String {
    loop {
        match input_opt(prompt) {
            None => return String::new(),
            Some(s) if !s.is_empty() => return s,
            _ => println!("Error: field cannot be empty."),
        }
    }
}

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

pub fn input_choice_value<'a>(prompt: &str, options: &'a [&'a str]) -> &'a str {
    assert!(
        !options.is_empty(),
        "input_choice_value: options cannot be empty"
    );
    options[input_choice(prompt, options)]
}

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
