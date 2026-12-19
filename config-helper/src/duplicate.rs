//! Rules for keys that appear more than once in a config file.

/// What to do when the same key appears more than once in a config file.
///
/// ```rust,no_run
/// use milsi_config::{Config, DuplicatePolicy};
///
/// fn main() -> Result<(), String> {
///     let cfg = Config::load_with_policy("config.env", DuplicatePolicy::Reject)?;
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DuplicatePolicy {
    /// Let the last value win. This is the default and the historical behavior.
    #[default]
    Overwrite,
    /// Keep the first value and ignore later ones.
    Ignore,
    /// Return an error listing every conflicting key and its values.
    Reject,
}

/// A key that appeared more than once, with all values seen for it.
///
/// This type is returned by code that inspects duplicates before deciding what
/// to do. The values are in the order they were found in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Duplicate {
    /// The key that was repeated.
    pub key: String,
    /// Every value found for the key, in file order.
    pub values: Vec<String>,
}
