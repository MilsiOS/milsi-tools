//! A map of configuration keys and values.

use crate::duplicate::DuplicatePolicy;
use crate::loader::{load_file, load_file_with_policy};
use crate::value::Value;
use std::collections::HashMap;
use std::path::Path;

/// A collection of configuration values.
///
/// Keys are strings. Values are [`Value`] enums. Use the `get_*` methods to
/// convert a value to the type you need.
///
/// ```rust
/// use milsi_config::Config;
///
/// let mut cfg = Config::new();
/// cfg.set("debug", true.into());
/// assert_eq!(cfg.get_bool("debug"), Some(true));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Config {
    data: HashMap<String, Value>,
}

impl Config {
    /// Create an empty config.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let cfg = Config::new();
    /// assert!(cfg.is_empty());
    /// ```
    pub fn new() -> Self {
        Config {
            data: HashMap::new(),
        }
    }

    /// Load a file chosen by its extension.
    ///
    /// Supported extensions are `toml`, `yaml`, `yml`, `ini` and `env`.
    /// Repeated keys use [`DuplicatePolicy::Overwrite`], so the last value wins.
    /// Use [`Config::load_with_policy`] to change that.
    ///
    /// Returns an error string if the file cannot be read or parsed.
    ///
    /// ```rust,no_run
    /// use milsi_config::Config;
    ///
    /// fn main() -> Result<(), String> {
    ///     let cfg = Config::load("config.toml")?;
    ///     Ok(())
    /// }
    /// ```
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let data = load_file(path.as_ref())?;
        Ok(Config { data })
    }

    /// Load a file with a specific rule for repeated keys.
    ///
    /// [`DuplicatePolicy::Reject`] returns an error listing every key that
    /// appeared more than once.
    ///
    /// ```rust,no_run
    /// use milsi_config::{Config, DuplicatePolicy};
    ///
    /// fn main() -> Result<(), String> {
    ///     let cfg = Config::load_with_policy("config.env", DuplicatePolicy::Ignore)?;
    ///     Ok(())
    /// }
    /// ```
    pub fn load_with_policy<P: AsRef<Path>>(
        path: P,
        policy: DuplicatePolicy,
    ) -> Result<Self, String> {
        let data = load_file_with_policy(path.as_ref(), policy)?;
        Ok(Config { data })
    }

    /// Build a config from an existing map.
    ///
    /// ```rust
    /// use milsi_config::{Config, Value};
    /// use std::collections::HashMap;
    ///
    /// let mut map = HashMap::new();
    /// map.insert("port".to_string(), Value::Int(80));
    /// let cfg = Config::from_map(map);
    /// assert_eq!(cfg.get_i64("port"), Some(80));
    /// ```
    pub fn from_map(data: HashMap<String, Value>) -> Self {
        Config { data }
    }

    /// Consume the config and return its map.
    ///
    /// ```rust
    /// use milsi_config::{Config, Value};
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("x", Value::Int(1));
    /// let map = cfg.into_map();
    /// assert_eq!(map.get("x"), Some(&Value::Int(1)));
    /// ```
    pub fn into_map(self) -> HashMap<String, Value> {
        self.data
    }

    /// Set a value, replacing an older value with the same key.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("host", "localhost".into());
    /// ```
    pub fn set(&mut self, key: &str, value: Value) {
        self.data.insert(key.to_string(), value);
    }

    /// Get a value by key.
    ///
    /// ```rust
    /// use milsi_config::{Config, Value};
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("port", Value::Int(42));
    /// assert_eq!(cfg.get("port"), Some(Value::Int(42)));
    /// ```
    pub fn get(&self, key: &str) -> Option<Value> {
        self.data.get(key).cloned()
    }

    /// Get a key as text.
    ///
    /// Numbers and booleans are converted to strings. [`Value::Null`] gives
    /// `None`.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("name", "Ada".into());
    /// assert_eq!(cfg.get_str("name").as_deref(), Some("Ada"));
    /// ```
    pub fn get_str(&self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| v.as_str())
    }

    /// Get a key as an `i64`.
    ///
    /// Text is trimmed and parsed. Floats are truncated.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("port", " 8080 ".into());
    /// assert_eq!(cfg.get_i64("port"), Some(8080));
    /// ```
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.as_i64())
    }

    /// Get a key as an `f64`.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("ratio", 0.5.into());
    /// assert_eq!(cfg.get_f64("ratio"), Some(0.5));
    /// ```
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| v.as_f64())
    }

    /// Get a key as a boolean.
    ///
    /// The strings `true`, `1`, `yes` and `on` mean true; `false`, `0`, `no`
    /// and `off` mean false. Case is ignored.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("debug", "YES".into());
    /// assert_eq!(cfg.get_bool("debug"), Some(true));
    /// ```
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|v| v.as_bool())
    }

    /// Check whether a key exists.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let cfg = Config::new();
    /// assert!(!cfg.contains("missing"));
    /// ```
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    /// List all keys in unspecified order.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("a", 1.into());
    /// assert_eq!(cfg.keys(), vec!["a".to_string()]);
    /// ```
    pub fn keys(&self) -> Vec<String> {
        self.data.keys().cloned().collect()
    }

    /// Copy all keys and values from another config into this one.
    ///
    /// Values from `other` replace existing values with the same key.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// let mut base = Config::new();
    /// base.set("a", 1.into());
    /// let mut extra = Config::new();
    /// extra.set("b", 2.into());
    /// base.merge(extra);
    /// assert_eq!(base.len(), 2);
    /// ```
    pub fn merge(&mut self, other: Config) {
        for (k, v) in other.data {
            self.data.insert(k, v);
        }
    }

    /// Add default values only for keys that are not set yet.
    ///
    /// ```rust
    /// use milsi_config::{Config, Value};
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("port", Value::Int(9000));
    /// cfg.apply_defaults(&[("port", Value::Int(80)), ("host", Value::Str("localhost".into()))]);
    /// assert_eq!(cfg.get_i64("port"), Some(9000));
    /// assert_eq!(cfg.get_str("host").as_deref(), Some("localhost"));
    /// ```
    pub fn apply_defaults(&mut self, defaults: &[(&str, Value)]) {
        for (k, v) in defaults {
            self.data.entry(k.to_string()).or_insert_with(|| v.clone());
        }
    }

    /// Count the keys.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// assert_eq!(Config::new().len(), 0);
    /// ```
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check whether the config has no keys.
    ///
    /// ```rust
    /// use milsi_config::Config;
    ///
    /// assert!(Config::new().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
