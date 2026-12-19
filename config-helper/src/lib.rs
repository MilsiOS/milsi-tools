//! Easy config loading for Rust.
//!
//! The crate is published as `milsi-config`, and its library is named
//! `milsi_config`. It reads `.toml`, `.yaml`, `.yml`, `.ini` and `.env` files
//! into one flat map of keys and [`Value`]s.
//!
//! ```rust
//! use milsi_config::Config;
//!
//! let mut cfg = Config::new();
//! cfg.set("host", "127.0.0.1".into());
//! cfg.set("port", 8080.into());
//! assert_eq!(cfg.get_str("host").as_deref(), Some("127.0.0.1"));
//! ```
//!
//! # Common tasks
//!
//! - Load a file with [`Config::load`] or [`Config::load_with_policy`].
//! - Read typed values with [`Config::get_str`], [`Config::get_i64`],
//!   [`Config::get_f64`] and [`Config::get_bool`].
//! - Fill in missing values with [`Config::apply_defaults`].
//! - Build a config step by step with [`ConfigBuilder`].
//! - Decide what happens to repeated keys with [`DuplicatePolicy`].
//! - Hash and compare secrets with [`sha256_hex`] and [`secure_eq`].
//!
//! # Flat keys
//!
//! Nested TOML tables and YAML mappings are joined with a dot. For example,
//! `[server]` with `port = 80` becomes the key `server.port`. INI sections work
//! the same way.

pub mod builder;
pub mod config;
pub mod duplicate;
pub mod loader;
pub mod security;
pub mod value;

pub use builder::ConfigBuilder;
pub use config::Config;
pub use duplicate::{Duplicate, DuplicatePolicy};
pub use loader::{load_file, load_file_with_policy};
pub use security::{secure_eq, sha1_hex, sha1_verify, sha256_hex, sha256_verify};
pub use value::Value;
