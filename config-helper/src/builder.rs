//! Build a config step by step, with environment overrides.

use crate::config::Config;
use crate::value::Value;
use std::collections::HashMap;

/// A small builder for [`Config`].
///
/// Use [`ConfigBuilder::default`] to add defaults and
/// [`ConfigBuilder::set`] to force a value. [`ConfigBuilder::env_override`]
/// reads an environment variable when it is present.
///
/// ```rust
/// use milsi_config::ConfigBuilder;
///
/// let cfg = ConfigBuilder::new()
///     .default("host", "127.0.0.1")
///     .set("port", 8080)
///     .build();
/// assert_eq!(cfg.get_str("host").as_deref(), Some("127.0.0.1"));
/// assert_eq!(cfg.get_i64("port"), Some(8080));
/// ```
#[derive(Debug, Default)]
pub struct ConfigBuilder {
    data: HashMap<String, Value>,
}

impl ConfigBuilder {
    /// Create an empty builder.
    ///
    /// ```rust
    /// use milsi_config::ConfigBuilder;
    ///
    /// let cfg = ConfigBuilder::new().build();
    /// assert!(cfg.is_empty());
    /// ```
    pub fn new() -> Self {
        ConfigBuilder {
            data: HashMap::new(),
        }
    }

    /// Start from the values of an existing config.
    ///
    /// ```rust
    /// use milsi_config::{Config, ConfigBuilder};
    ///
    /// let mut cfg = Config::new();
    /// cfg.set("key", "value".into());
    /// let built = ConfigBuilder::from_config(cfg).build();
    /// assert_eq!(built.get_str("key").as_deref(), Some("value"));
    /// ```
    pub fn from_config(cfg: Config) -> Self {
        ConfigBuilder {
            data: cfg.into_map(),
        }
    }

    /// Add a value only when the key is not set yet.
    ///
    /// Any type that converts into [`Value`] works, including `&str`, `i32`
    /// and `bool`.
    ///
    /// ```rust
    /// use milsi_config::ConfigBuilder;
    ///
    /// let cfg = ConfigBuilder::new()
    ///     .default("port", 3000)
    ///     .default("port", 8080)
    ///     .build();
    /// assert_eq!(cfg.get_i64("port"), Some(3000));
    /// ```
    pub fn default(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.data
            .entry(key.to_string())
            .or_insert_with(|| value.into());
        self
    }

    /// Set a value, replacing anything already stored under the key.
    ///
    /// ```rust
    /// use milsi_config::ConfigBuilder;
    ///
    /// let cfg = ConfigBuilder::new().set("port", 3000).set("port", 8080).build();
    /// assert_eq!(cfg.get_i64("port"), Some(8080));
    /// ```
    pub fn set(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.data.insert(key.to_string(), value.into());
        self
    }

    /// Override a key with the value of an environment variable.
    ///
    /// When the variable is missing or not valid Unicode, nothing changes.
    /// The value is stored as text, so use `get_i64` or `get_bool` to convert
    /// it later.
    ///
    /// ```rust
    /// use milsi_config::ConfigBuilder;
    ///
    /// let cfg = ConfigBuilder::new()
    ///     .default("host", "localhost")
    ///     .env_override("NO_SUCH_VARIABLE", "host")
    ///     .build();
    /// assert_eq!(cfg.get_str("host").as_deref(), Some("localhost"));
    /// ```
    pub fn env_override(mut self, env_key: &str, config_key: &str) -> Self {
        if let Ok(v) = std::env::var(env_key) {
            self.data.insert(config_key.to_string(), Value::Str(v));
        }
        self
    }

    /// Finish building and return the config.
    ///
    /// ```rust
    /// use milsi_config::ConfigBuilder;
    ///
    /// let cfg = ConfigBuilder::new().build();
    /// assert!(cfg.is_empty());
    /// ```
    pub fn build(self) -> Config {
        Config::from_map(self.data)
    }
}
