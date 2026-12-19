use crate::duplicate::DuplicatePolicy;
use crate::loader::{load_file, load_file_with_policy};
use crate::value::Value;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Config {
    data: HashMap<String, Value>,
}

impl Config {
    pub fn new() -> Self {
        Config {
            data: HashMap::new(),
        }
    }

    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let data = load_file(path.as_ref())?;
        Ok(Config { data })
    }

    /// Load a file with a specific policy for repeated keys.
    pub fn load_with_policy<P: AsRef<Path>>(
        path: P,
        policy: DuplicatePolicy,
    ) -> Result<Self, String> {
        let data = load_file_with_policy(path.as_ref(), policy)?;
        Ok(Config { data })
    }

    pub fn from_map(data: HashMap<String, Value>) -> Self {
        Config { data }
    }

    pub fn into_map(self) -> HashMap<String, Value> {
        self.data
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.data.insert(key.to_string(), value);
    }

    pub fn get(&self, key: &str) -> Option<Value> {
        self.data.get(key).cloned()
    }

    pub fn get_str(&self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| v.as_str())
    }

    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.as_i64())
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| v.as_f64())
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|v| v.as_bool())
    }

    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    pub fn keys(&self) -> Vec<String> {
        self.data.keys().cloned().collect()
    }

    pub fn merge(&mut self, other: Config) {
        for (k, v) in other.data {
            self.data.insert(k, v);
        }
    }

    pub fn apply_defaults(&mut self, defaults: &[(&str, Value)]) {
        for (k, v) in defaults {
            self.data.entry(k.to_string()).or_insert_with(|| v.clone());
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
