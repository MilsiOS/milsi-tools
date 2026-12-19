/// What to do when the same key appears more than once in a config file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DuplicatePolicy {
    /// Let the last value win (current behavior).
    #[default]
    Overwrite,
    /// Keep the first value and ignore later ones.
    Ignore,
    /// Return an error listing every conflicting key.
    Reject,
}

/// A key that appeared more than once, with all values seen for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Duplicate {
    pub key: String,
    pub values: Vec<String>,
}
