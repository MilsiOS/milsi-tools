pub mod builder;
pub mod config;
pub mod duplicate;
pub mod loader;
pub mod value;

pub use builder::ConfigBuilder;
pub use config::Config;
pub use duplicate::{Duplicate, DuplicatePolicy};
pub use loader::{load_file, load_file_with_policy};
pub use value::Value;
