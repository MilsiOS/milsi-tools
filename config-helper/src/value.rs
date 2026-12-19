//! Values stored in a config and ways to read them as Rust types.

/// One configuration value.
///
/// ```rust
/// use milsi_config::Value;
///
/// let value = Value::from("yes");
/// assert_eq!(value.as_bool(), Some(true));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Text, for example a host name or a path.
    Str(String),
    /// A whole number.
    Int(i64),
    /// A decimal number.
    Float(f64),
    /// `true` or `false`.
    Bool(bool),
    /// No value. Arrays in loaded files also become `Null`.
    Null,
}

impl Value {
    /// Return the value as text.
    ///
    /// Numbers and booleans are converted to strings. [`Value::Null`] gives
    /// `None`.
    ///
    /// ```rust
    /// use milsi_config::Value;
    ///
    /// assert_eq!(Value::Int(42).as_str(), Some("42".to_string()));
    /// assert_eq!(Value::Null.as_str(), None);
    /// ```
    pub fn as_str(&self) -> Option<String> {
        match self {
            Value::Str(s) => Some(s.clone()),
            Value::Int(i) => Some(i.to_string()),
            Value::Float(f) => Some(f.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            Value::Null => None,
        }
    }

    /// Return the value as an `i64`.
    ///
    /// Text is trimmed and parsed. Floats are truncated toward zero. Booleans
    /// become `1` or `0`.
    ///
    /// ```rust
    /// use milsi_config::Value;
    ///
    /// assert_eq!(Value::Str(" 12 ".into()).as_i64(), Some(12));
    /// assert_eq!(Value::Bool(true).as_i64(), Some(1));
    /// ```
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Str(s) => s.trim().parse().ok(),
            Value::Float(f) => Some(*f as i64),
            Value::Bool(b) => Some(*b as i64),
            Value::Null => None,
        }
    }

    /// Return the value as an `f64`.
    ///
    /// Text is trimmed and parsed. Booleans become `1.0` or `0.0`.
    ///
    /// ```rust
    /// use milsi_config::Value;
    ///
    /// assert_eq!(Value::Int(3).as_f64(), Some(3.0));
    /// assert_eq!(Value::Str("2.5".into()).as_f64(), Some(2.5));
    /// ```
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(i) => Some(*i as f64),
            Value::Str(s) => s.trim().parse().ok(),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            Value::Null => None,
        }
    }

    /// Return the value as a boolean.
    ///
    /// Text accepts `true`, `1`, `yes`, `on`, `false`, `0`, `no` and `off`,
    /// ignoring case and spaces. Numbers are true when they are not zero.
    ///
    /// ```rust
    /// use milsi_config::Value;
    ///
    /// assert_eq!(Value::Str("OFF".into()).as_bool(), Some(false));
    /// assert_eq!(Value::Str("maybe".into()).as_bool(), None);
    /// ```
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            Value::Str(s) => match s.trim().to_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(true),
                "false" | "0" | "no" | "off" => Some(false),
                _ => None,
            },
            Value::Int(i) => Some(*i != 0),
            Value::Float(f) => Some(*f != 0.0),
            Value::Null => None,
        }
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::Str(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::Str(s.to_string())
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Value::Int(i)
    }
}

impl From<i32> for Value {
    fn from(i: i32) -> Self {
        Value::Int(i as i64)
    }
}

impl From<u16> for Value {
    fn from(i: u16) -> Self {
        Value::Int(i as i64)
    }
}

impl From<u32> for Value {
    fn from(i: u32) -> Self {
        Value::Int(i as i64)
    }
}

impl From<usize> for Value {
    fn from(i: usize) -> Self {
        Value::Int(i as i64)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::Float(f)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}
